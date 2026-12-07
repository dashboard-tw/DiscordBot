//! Fetching a card's rows and drawing its chart or image.

use super::{
    list::{Extras, build_view},
    rows::{fields_for, page_size, row_image},
    state::State,
};
use crate::{app::Data, logger};
use poise::serenity_prelude::CreateAttachment;
use serde_json::{Map, Value};
use std::{collections::HashMap, sync::Arc};
use twdash_core::datasets::{DatasetResponse, Endpoint, Query};
use twdash_core::presentation::presentation;
use twdash_core::{image::Image, presentation::Presentation, schema::Field};
use twdash_render::chart::{self, ChartKind, ChartOptions};

pub(super) const CHART_FILE: &str = "chart.png";

pub struct Rendered {
    pub components: Value,
    pub attachment: Option<CreateAttachment>,
}

pub(super) fn chart_subtitle(response: &DatasetResponse<Value>) -> String {
    let agency = response
        .body
        .pointer("/meta/source/agency")
        .and_then(Value::as_str)
        .unwrap_or("");
    let time = response
        .body
        .pointer("/meta/last_observed_at")
        .and_then(Value::as_str)
        .and_then(|t| {
            t.split_once('T')
                .map(|(d, h)| format!("{d} {}", h.get(..5).unwrap_or("")))
        })
        .unwrap_or_default();
    [agency, time.as_str()]
        .iter()
        .filter(|s| !s.is_empty())
        .copied()
        .collect::<Vec<_>>()
        .join("｜")
}

/// Keys that name a station both in latest rows and in the station list.
pub(super) const SITE_KEYS: &[&str] = &[
    "site_id",
    "station_id",
    "reservoir_id",
    "station_uid",
    "station_code",
];

pub(super) fn has_sites(dataset: &str) -> bool {
    twdash_core::models::DATASETS
        .iter()
        .chain(twdash_core::models::stations::DATASETS.iter())
        .any(|(id, _, sites)| *id == dataset && *sites)
}

pub(super) fn site_key(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => Some(s.trim().to_owned()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

/// The station key latest rows identify themselves by, when they carry no station name.
pub(super) fn unnamed_site_key(rows: &[Value]) -> Option<&'static str> {
    if rows.is_empty() || rows.iter().any(|r| r.get("name").is_some()) {
        return None;
    }
    SITE_KEYS
        .iter()
        .copied()
        .find(|key| rows.iter().all(|r| r.get(*key).is_some()))
}

/// Copies each station's name and county from the station list onto rows that only carry
/// its id, so cards and charts say "臺北市 士林" instead of "測站編號 11".
pub fn attach_sites(rows: &mut [Value], sites: &[Value]) {
    let Some(key) = unnamed_site_key(rows) else {
        return;
    };
    let index: HashMap<String, &Map<String, Value>> = sites
        .iter()
        .filter_map(Value::as_object)
        .filter_map(|site| site.get(key).and_then(site_key).map(|id| (id, site)))
        .collect();
    for row in rows.iter_mut().filter_map(Value::as_object_mut) {
        let Some(site) = row
            .get(key)
            .and_then(site_key)
            .and_then(|id| index.get(&id))
        else {
            continue;
        };
        for field in ["name", "county_code"] {
            if !row.contains_key(field)
                && let Some(value) = site.get(field).filter(|v| !v.is_null())
            {
                row.insert(field.to_owned(), value.clone());
            }
        }
    }
}

/// Fetches the rows for `state` and renders the card with its chart or image.
pub async fn render(data: &Data, state: &mut State) -> Result<Rendered, String> {
    let mut response = data
        .datasets
        .request::<Value>(
            &state.dataset,
            state.endpoint,
            Query {
                county: state.county.clone(),
                site: state.site.clone(),
            },
        )
        .await
        .map_err(|error| {
            logger::error!(
                "Dataset {}/{} failed: {error}",
                state.dataset,
                state.endpoint.as_str()
            );
            "目前無法取得資訊，可能是來源服務暫時異常或查詢條件不受支援，請稍後再試。".to_owned()
        })?;
    // Latest rows of some datasets name stations only by id; borrow names from the station list.
    let needs_names = matches!(state.endpoint, Endpoint::Latest)
        && has_sites(&state.dataset)
        && response.body["data"]
            .as_array()
            .is_some_and(|rows| unnamed_site_key(rows).is_some());
    let mut names_version = None;
    if needs_names {
        let query = Query {
            county: state.county.clone(),
            site: None,
        };
        match data
            .datasets
            .request::<Value>(&state.dataset, Endpoint::Sites, query)
            .await
        {
            Ok(sites) => {
                names_version = Some(sites.version);
                let sites = sites.body["data"].as_array().cloned().unwrap_or_default();
                if let Some(rows) = response.body["data"].as_array_mut() {
                    attach_sites(rows, &sites);
                }
            }
            Err(error) => logger::error!("Station names for {} failed: {error}", state.dataset),
        }
    }
    let info = presentation(&state.dataset);
    let fields = fields_for(&info, state.endpoint);
    let rows = response.body["data"]
        .as_array()
        .cloned()
        .unwrap_or_default();
    let size = page_size(&state.dataset, state.endpoint, fields);

    let mut attachment = None;
    let mut media = None;
    let mut media_alt = String::new();
    let mut chart_options = None;
    let page_row = rows.get((state.page as usize).saturating_sub(1) * size);
    if let Some(url) =
        page_row.and_then(|row| row_image(&state.dataset, state.endpoint, fields, row))
    {
        match image(data, &url).await {
            Ok(file) => {
                media = Some(format!("attachment://{}", file.filename));
                media_alt = info.title.to_owned();
                attachment = Some(CreateAttachment::bytes(
                    file.bytes.clone(),
                    file.filename.clone(),
                ));
            }
            Err(error) => logger::error!("Dataset image download failed: {error}"),
        }
    } else if matches!(state.endpoint, Endpoint::Latest) {
        let key = ChartKey {
            dataset: state.dataset.clone(),
            endpoint: state.endpoint,
            county: state.county.clone(),
            site: state.site.clone(),
            measure: state.measure,
            chart: state.chart,
            data: response.version,
            names: names_version,
        };
        let chart = match data.charts.get(&key) {
            Some(chart) => Some(chart),
            None => draw_chart(&info, fields, &rows, &response, state)
                .await
                .map(|chart| {
                    let chart = Arc::new(chart);
                    // The card's buttons ask again with the choice made here, so keep the
                    // chart under that choice as well.
                    let chosen = ChartKey {
                        measure: chart.measure_index(),
                        chart: Some(chart.options.kind),
                        ..key.clone()
                    };
                    if chosen != key {
                        data.charts.insert(chosen, chart.clone(), chart.png.len());
                    }
                    data.charts.insert(key, chart.clone(), chart.png.len());
                    chart
                }),
        };
        if let Some(chart) = chart {
            let options = &chart.options;
            attachment = Some(CreateAttachment::bytes(chart.png.clone(), CHART_FILE));
            media = Some(format!("attachment://{CHART_FILE}"));
            media_alt = format!("{}：{}", info.title, options.measure.label);
            state.measure = chart.measure_index();
            state.chart = Some(options.kind);
            chart_options = Some(options.clone());
        }
    }
    let extras = Extras {
        chart: chart_options.as_ref(),
        media,
        media_alt,
    };
    let components = build_view(state, &response, &extras).map_err(str::to_owned)?;
    Ok(Rendered {
        components,
        attachment,
    })
}

/// What identifies a drawn chart: the query, the chart the user picked and the data it shows.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ChartKey {
    dataset: String,
    endpoint: Endpoint,
    county: Option<String>,
    site: Option<String>,
    measure: Option<usize>,
    chart: Option<ChartKind>,
    /// Version of the rows, and of the station list their names came from.
    data: u64,
    names: Option<u64>,
}

/// A drawn chart and the choices it offers.
pub struct CachedChart {
    options: ChartOptions,
    png: Vec<u8>,
}

impl CachedChart {
    /// Position of the shown measure in the chart's measure list.
    fn measure_index(&self) -> Option<usize> {
        let shown = self.options.measure.key;
        self.options.measures.iter().position(|f| f.key == shown)
    }
}

/// Plans and draws the chart for `rows`, or `None` when they have nothing to chart.
async fn draw_chart(
    info: &Presentation,
    fields: &[Field],
    rows: &[Value],
    response: &DatasetResponse<Value>,
    state: &State,
) -> Option<CachedChart> {
    let measure_key = state.measure.and_then(|i| {
        chart::plan(info.title, "", fields, rows, None, None)
            .and_then(|(o, _)| o.measures.get(i).map(|f| f.key))
    });
    let subtitle = chart_subtitle(response);
    let (options, spec) = chart::plan(
        info.title,
        &subtitle,
        fields,
        rows,
        measure_key,
        state.chart,
    )?;
    let rendered =
        tokio::task::spawn_blocking(move || chart::render(&spec).map_err(|e| e.to_string())).await;
    match rendered {
        Ok(Ok(png)) => Some(CachedChart { options, png }),
        Ok(Err(error)) => {
            logger::error!(
                "Chart for {} failed; sending text only: {error}",
                state.dataset
            );
            None
        }
        Err(error) => {
            logger::error!("Chart task for {} failed: {error}", state.dataset);
            None
        }
    }
}

/// A dataset image, downloaded at most once per `IMAGE_TTL`.
async fn image(data: &Data, url: &str) -> Result<Arc<Image>, twdash_core::Error> {
    if let Some(image) = data.images.get(&url.to_owned()) {
        return Ok(image);
    }
    let image = Arc::new(twdash_core::image::download(url).await?);
    data.images
        .insert(url.to_owned(), image.clone(), image.bytes.len());
    Ok(image)
}
