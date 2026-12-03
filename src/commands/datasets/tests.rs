use super::*;
use serde_json::json;
use std::time::Duration;

#[tokio::test]
async fn chart_errors_and_panics_fall_back_to_text() {
    assert!(
        optional_chart(|| Err("font unavailable".to_owned()))
            .await
            .is_none()
    );
    assert!(optional_chart(|| panic!("renderer failed")).await.is_none());
    assert!(optional_chart(|| Ok(None)).await.is_none());
    let chart = optional_chart(|| Ok(Some(CreateAttachment::bytes(vec![1], "chart.png"))))
        .await
        .unwrap();
    assert_eq!(chart.filename, "chart.png");
}

#[tokio::test]
async fn image_reply_falls_back_to_text_for_blocked_urls() {
    for url in [
        "invalid://image",
        "http://127.0.0.1/image.png",
        "https://169.254.169.254/latest/meta-data/",
        "https://example.com/image.png",
    ] {
        let (embed, attachment) = attach_image(CreateEmbed::new().title("test").image(url))
            .await
            .unwrap();
        assert!(attachment.is_none(), "{url}");
        let embed = serde_json::to_value(embed).unwrap();
        assert_eq!(embed["title"], "test");
        assert!(embed.get("image").is_none(), "{url}");
    }
}

#[test]
fn generated_chart_is_png_and_skips_embeds_with_an_existing_image() {
    let response = DatasetResponse {
        body: json!({"data": [
            {"station_id": "A", "temp_c": 20.0},
            {"station_id": "B", "temp_c": 25.0},
        ]}),
        cached: false,
        age: Duration::ZERO,
    };
    let plain_embed = build_embed("weather_obs", Endpoint::Latest, &response, 1).unwrap();
    let chart = generated_chart(&plain_embed, "weather_obs", Endpoint::Latest, &response, 1)
        .unwrap()
        .unwrap();
    assert_eq!(&chart.data[..8], b"\x89PNG\r\n\x1a\n");

    let image_embed = CreateEmbed::new().image("https://example.com/image.png");
    assert!(
        generated_chart(&image_embed, "weather_obs", Endpoint::Latest, &response, 1)
            .unwrap()
            .is_none()
    );
}

#[test]
fn dimensionless_indices_generate_charts_but_identifiers_do_not() {
    for (dataset, key) in [
        ("aqi_obs", "aqi"),
        ("uv_obs", "uvi"),
        ("aqi_forecast", "aqi"),
    ] {
        let response = DatasetResponse {
            body: json!({"data": [{"site_id": "001", key: " 7.5 "}]}),
            cached: false,
            age: Duration::ZERO,
        };
        let chart =
            generated_chart(&CreateEmbed::new(), dataset, Endpoint::Latest, &response, 1).unwrap();
        assert!(chart.is_some(), "{dataset} should render {key}");
    }
    let response = DatasetResponse {
        body: json!({"data": [{"station_id": "12345", "county_code": "63000", "temp_c": null}]}),
        cached: false,
        age: Duration::ZERO,
    };
    assert!(
        generated_chart(
            &CreateEmbed::new(),
            "weather_obs",
            Endpoint::Latest,
            &response,
            1
        )
        .unwrap()
        .is_none()
    );
}

#[test]
fn charts_follow_pages_support_single_rows_and_skip_sites() {
    let response = DatasetResponse {
        body: json!({"data": [
            {"station_id": "A", "temp_c": 20},
            {"station_id": "B", "temp_c": 22},
            {"station_id": "C", "temp_c": 23},
            {"station_id": "D", "temp_c": -5}
        ]}),
        cached: false,
        age: Duration::ZERO,
    };
    let embed = CreateEmbed::new();
    let first = generated_chart(&embed, "weather_obs", Endpoint::Latest, &response, 1)
        .unwrap()
        .unwrap();
    let second = generated_chart(&embed, "weather_obs", Endpoint::Latest, &response, 2)
        .unwrap()
        .unwrap();
    assert_ne!(first.data, second.data);
    let decoder = png::Decoder::new(std::io::Cursor::new(&second.data));
    let mut reader = decoder.read_info().unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap_or(0)];
    let info = reader.next_frame(&mut pixels).unwrap();
    assert_eq!((info.width, info.height), (1200, 630));
    for page in [0, 3, u32::MAX] {
        assert!(
            generated_chart(&embed, "weather_obs", Endpoint::Latest, &response, page)
                .unwrap()
                .is_none()
        );
    }
    assert!(
        generated_chart(&embed, "weather_obs", Endpoint::Sites, &response, 1)
            .unwrap()
            .is_none()
    );
}

#[tokio::test]
async fn generated_chart_reply_keeps_attachment_reference() {
    let attachment = CreateAttachment::bytes(vec![1, 2, 3], "dataset-chart.png");
    let (embed, downloaded) =
        attach_image(CreateEmbed::new().image("attachment://dataset-chart.png"))
            .await
            .unwrap();
    assert!(downloaded.is_none());
    let value = serde_json::to_value(&embed).unwrap();
    assert_eq!(
        value["image"]["url"],
        format!("attachment://{}", attachment.filename)
    );
    build_reply(embed, Some(attachment)).await.unwrap();
}

#[test]
fn single_page_commands_have_no_page_parameter() {
    let commands = crate::commands::all();
    let single_page = [
        "radar_image",
        "satellite_image",
        "radar_layer",
        "cloud_layer",
        "wind_layer",
        "power_load",
    ];
    for name in single_page {
        let command = commands
            .iter()
            .flat_map(|group| &group.subcommands)
            .find(|command| command.name == name)
            .unwrap();
        assert!(
            !command
                .parameters
                .iter()
                .any(|parameter| parameter.name == "page"),
            "{name}"
        );
    }
    let observation = commands
        .iter()
        .flat_map(|group| &group.subcommands)
        .find(|command| command.name == "observation")
        .unwrap();
    assert!(
        observation
            .parameters
            .iter()
            .any(|parameter| parameter.name == "page")
    );
}

#[test]
fn image_urls_are_rendered_as_images_without_truncation() {
    for (dataset, key, url, expected) in [
        (
            "radar_image",
            "url",
            "/images/radar_test.png",
            "https://dashboard.tw/images/radar_test.png",
        ),
        (
            "earthquake",
            "image_url",
            "https://example.com/earthquake_test.png",
            "https://example.com/earthquake_test.png",
        ),
    ] {
        let long_url = format!("{url}?signature={}", "a".repeat(150));
        let response = DatasetResponse {
            body: json!({"data": [{key: long_url, "observed_at": "2026-11-22"}, {key: "/images/second.png"}]}),
            cached: false,
            age: Duration::ZERO,
        };
        let first =
            serde_json::to_value(build_embed(dataset, Endpoint::Latest, &response, 1).unwrap())
                .unwrap();
        assert_eq!(
            first["image"]["url"],
            format!("{expected}?signature={}", "a".repeat(150))
        );
        assert!(!first["fields"].to_string().contains("signature="));
        let second =
            serde_json::to_value(build_embed(dataset, Endpoint::Latest, &response, 2).unwrap())
                .unwrap();
        assert_eq!(
            second["image"]["url"],
            "https://dashboard.tw/images/second.png"
        );
    }
}

#[test]
fn missing_or_unsupported_image_urls_are_not_embedded() {
    for url in [
        Value::Null,
        json!("  "),
        json!("javascript:alert(1)"),
        json!("file:///image.png"),
    ] {
        let response = DatasetResponse {
            body: json!({"data": [{"url": url}]}),
            cached: false,
            age: Duration::ZERO,
        };
        let embed = serde_json::to_value(
            build_embed("radar_image", Endpoint::Latest, &response, 1).unwrap(),
        )
        .unwrap();
        assert!(embed.get("image").is_none());
    }
}

#[test]
fn county_input_accepts_names_codes_and_empty_values() {
    for input in ["台北市", "臺北市", " 63000 "] {
        assert_eq!(county_code(Some(input.into())), Ok(Some("63000".into())));
    }
    assert_eq!(county_code(None), Ok(None));
    assert_eq!(county_code(Some("  ".into())), Ok(None));
    assert!(county_code(Some("invalid".into())).is_err());
}

#[test]
fn embed_pagination_selects_rows_and_rejects_out_of_range_pages() {
    let rows: Vec<_> = (1..=4)
        .map(|id| json!({"station_id": format!("station-{id}"), "temp_c": 25.5}))
        .collect();
    let response = DatasetResponse {
        body: json!({"data": rows}),
        cached: true,
        age: Duration::from_secs(30),
    };

    let first =
        serde_json::to_value(build_embed("weather_obs", Endpoint::Latest, &response, 1).unwrap())
            .unwrap();
    assert_eq!(first["fields"].as_array().unwrap().len(), 3);
    assert_eq!(first["fields"][0]["name"], "station-1");
    assert_eq!(first["fields"][2]["name"], "station-3");

    let second =
        serde_json::to_value(build_embed("weather_obs", Endpoint::Latest, &response, 2).unwrap())
            .unwrap();
    assert_eq!(second["fields"].as_array().unwrap().len(), 1);
    assert_eq!(second["fields"][0]["name"], "station-4");
    assert!(
        second["fields"][0]["value"]
            .as_str()
            .unwrap()
            .contains("25.5")
    );
    assert!(
        second["footer"]["text"]
            .as_str()
            .unwrap()
            .contains("第2/2頁")
    );
    assert!(build_embed("weather_obs", Endpoint::Latest, &response, 0).is_err());
    assert!(build_embed("weather_obs", Endpoint::Latest, &response, 3).is_err());
}
