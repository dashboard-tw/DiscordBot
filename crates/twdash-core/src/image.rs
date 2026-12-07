use std::{
    net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr},
    time::Duration,
};

use reqwest::{Client, ClientBuilder, Url, redirect};

use crate::Error;

/// A downloaded image and a file name with its real extension.
#[derive(Debug)]
pub struct Image {
    pub bytes: Vec<u8>,
    pub filename: String,
}

const MAX_IMAGE_BYTES: usize = 8 * 1024 * 1024;
const HTTPS_PORT: u16 = 443;
const ALLOWED_IMAGE_HOSTS: &[&str] = &["dashboard.tw", "scweb.cwa.gov.tw"];

fn image_extension(content_type: &str) -> Option<&'static str> {
    match content_type.split(';').next()?.trim() {
        "image/png" => Some("png"),
        "image/jpeg" => Some("jpg"),
        "image/gif" => Some("gif"),
        "image/webp" => Some("webp"),
        _ => None,
    }
}

fn allowed_url(raw: &str) -> Option<Url> {
    let url = Url::parse(raw).ok()?;
    let allowed = url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port_or_known_default() == Some(HTTPS_PORT)
        && url
            .host_str()
            .is_some_and(|host| ALLOWED_IMAGE_HOSTS.contains(&host));
    allowed.then_some(url)
}

fn is_public_ipv4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_broadcast()
        || ip.is_documentation()
        || ip.is_multicast()
        || a == 0
        || (a == 100 && (64..128).contains(&b))
        || (a == 192 && b == 0 && c == 0)
        || (a == 198 && (b & 0xfe) == 18)
        || a >= 240)
}

fn is_public_ipv6(ip: Ipv6Addr) -> bool {
    let s = ip.segments();
    (s[0] & 0xe000) == 0x2000
        && !((s[0] == 0x2001 && s[1] < 0x0200)
            || (s[0] == 0x2001 && s[1] == 0x0db8)
            || s[0] == 0x2002
            || (s[0] & 0xfff0) == 0x3ff0)
}

fn is_public_ip(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_ipv4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(mapped) => is_public_ipv4(mapped),
            None => is_public_ipv6(ip),
        },
    }
}

async fn resolve_public(host: &str) -> Result<Vec<SocketAddr>, Error> {
    let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host, HTTPS_PORT))
        .await
        .map_err(|_| Error::network("Failed to resolve image host"))?
        .collect();
    if addrs.is_empty() || !addrs.iter().all(|addr| is_public_ip(addr.ip())) {
        return Err(Error::invalid(
            "Image host resolves to a non-public address",
        ));
    }
    Ok(addrs)
}

fn client_builder() -> ClientBuilder {
    Client::builder()
        .user_agent("TWDashboard/1.0")
        .redirect(redirect::Policy::none())
        .timeout(Duration::from_secs(15))
}

async fn fetch(client: &Client, url: Url) -> Result<Image, Error> {
    let mut response = client
        .get(url)
        .send()
        .await
        .map_err(|_| Error::network("Failed to download image"))?;
    if !response.status().is_success() {
        return Err(Error::upstream("Image service returned an error"));
    }
    let extension = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|value| value.to_str().ok())
        .and_then(image_extension)
        .ok_or_else(|| Error::invalid("Unsupported image content type"))?;
    if response
        .content_length()
        .is_some_and(|size| size > MAX_IMAGE_BYTES as u64)
    {
        return Err(Error::upstream("Image exceeds the 8 MiB size limit"));
    }
    let mut bytes = Vec::new();
    while let Some(chunk) = response
        .chunk()
        .await
        .map_err(|_| Error::network("Image download interrupted"))?
    {
        if bytes.len() + chunk.len() > MAX_IMAGE_BYTES {
            return Err(Error::upstream("Image exceeds the 8 MiB size limit"));
        }
        bytes.extend_from_slice(&chunk);
    }
    if bytes.is_empty() {
        return Err(Error::upstream("Image response is empty"));
    }
    Ok(Image {
        bytes,
        filename: format!("dataset-image.{extension}"),
    })
}

pub async fn download(raw: &str) -> Result<Image, Error> {
    let url = allowed_url(raw).ok_or_else(|| Error::invalid("Image URL is not allowed"))?;
    let host = url
        .host_str()
        .ok_or_else(|| Error::invalid("Image URL has no host"))?
        .to_owned();
    let addrs = resolve_public(&host).await?;
    let client = client_builder().resolve_to_addrs(&host, &addrs).build()?;
    fetch(&client, url).await
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::{
        io::{AsyncReadExt, AsyncWriteExt},
        net::TcpListener,
        task::JoinHandle,
    };

    async fn serve_once(response: Vec<u8>) -> (String, JoinHandle<()>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}/image", listener.local_addr().unwrap());
        let server = tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 4096];
            assert!(socket.read(&mut request).await.unwrap() > 0);
            socket.write_all(&response).await.unwrap();
        });
        (url, server)
    }

    #[tokio::test]
    async fn image_fetch_uses_memory_and_rejects_invalid_responses() {
        let client = client_builder().build().unwrap();
        for (headers, body, valid) in [
            (
                "Content-Type: image/png\r\n",
                b"image bytes".as_slice(),
                true,
            ),
            (
                "Content-Type: text/html\r\n",
                b"not an image".as_slice(),
                false,
            ),
            ("Content-Type: image/png\r\n", b"".as_slice(), false),
            (
                "Content-Type: image/png\r\nContent-Length: 8388609\r\n",
                b"".as_slice(),
                false,
            ),
        ] {
            let mut response =
                format!("HTTP/1.1 200 OK\r\n{headers}Connection: close\r\n\r\n").into_bytes();
            response.extend_from_slice(body);
            let (url, server) = serve_once(response).await;
            let result = fetch(&client, Url::parse(&url).unwrap()).await;
            if valid {
                let attachment = result.unwrap();
                assert_eq!(attachment.filename, "dataset-image.png");
                assert_eq!(attachment.bytes, body);
            } else {
                assert!(result.is_err());
            }
            server.await.unwrap();
        }
        assert_eq!(image_extension("image/jpeg; charset=binary"), Some("jpg"));
        assert_eq!(image_extension("image/svg+xml"), None);
    }

    #[tokio::test]
    async fn image_fetch_does_not_follow_redirects() {
        let (target, target_server) = serve_once(
            b"HTTP/1.1 200 OK\r\nContent-Type: image/png\r\nConnection: close\r\n\r\npng".to_vec(),
        )
        .await;
        let (url, server) = serve_once(
            format!("HTTP/1.1 302 Found\r\nLocation: {target}\r\nConnection: close\r\n\r\n")
                .into_bytes(),
        )
        .await;
        let client = client_builder().build().unwrap();
        assert!(fetch(&client, Url::parse(&url).unwrap()).await.is_err());
        server.await.unwrap();
        target_server.abort();
    }

    #[test]
    fn only_allowed_https_hosts_are_accepted() {
        for url in [
            "https://dashboard.tw/api/v1/images/radar/test.png",
            "https://scweb.cwa.gov.tw/webdata/OLDEQ/202611/test_H.png",
            "https://DASHBOARD.TW/images/test.png",
            "https://dashboard.tw:443/images/test.png",
        ] {
            assert!(allowed_url(url).is_some(), "{url}");
        }
        for url in [
            "http://dashboard.tw/images/test.png",
            "https://example.com/test.png",
            "https://evil.dashboard.tw/test.png",
            "https://dashboard.tw.evil.com/test.png",
            "https://user:pass@dashboard.tw/test.png",
            "https://dashboard.tw:8443/test.png",
            "https://127.0.0.1/test.png",
            "https://[::1]/test.png",
            "ftp://dashboard.tw/test.png",
            "file:///etc/passwd",
            "invalid://image",
            "not a url",
        ] {
            assert!(allowed_url(url).is_none(), "{url}");
        }
    }

    #[test]
    fn private_and_reserved_addresses_are_rejected() {
        for ip in [
            "0.0.0.0",
            "0.1.2.3",
            "10.0.0.1",
            "100.64.0.1",
            "100.127.255.254",
            "127.0.0.1",
            "169.254.169.254",
            "172.16.0.1",
            "172.31.255.255",
            "192.0.0.8",
            "192.0.2.1",
            "192.168.1.1",
            "198.18.0.1",
            "198.51.100.1",
            "203.0.113.1",
            "224.0.0.1",
            "240.0.0.1",
            "255.255.255.255",
            "::",
            "::1",
            "::ffff:127.0.0.1",
            "::ffff:10.0.0.1",
            "::127.0.0.1",
            "64:ff9b::a00:1",
            "100::1",
            "2001::1",
            "2001:db8::1",
            "2002:a00:1::1",
            "3fff::1",
            "fc00::1",
            "fd12:3456::1",
            "fe80::1",
            "fec0::1",
            "ff02::1",
        ] {
            assert!(!is_public_ip(ip.parse().unwrap()), "{ip}");
        }
        for ip in [
            "1.1.1.1",
            "100.63.255.255",
            "100.128.0.1",
            "172.32.0.1",
            "203.66.0.1",
            "::ffff:8.8.8.8",
            "2001:4860:4860::8888",
            "2606:4700::1111",
        ] {
            assert!(is_public_ip(ip.parse().unwrap()), "{ip}");
        }
    }

    #[tokio::test]
    async fn download_rejects_urls_outside_the_allowlist() {
        for url in [
            "http://127.0.0.1/image.png",
            "https://127.0.0.1/image.png",
            "https://169.254.169.254/latest/meta-data/",
            "https://example.com/image.png",
        ] {
            assert!(download(url).await.is_err(), "{url}");
        }
    }
}
