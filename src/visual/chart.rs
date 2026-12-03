use plotters::prelude::*;
use poise::serenity_prelude::{CreateAttachment, CreateEmbed};
use serde_json::Value;
use std::sync::OnceLock;

const CHART_FONT: &str = "Twdash Noto Sans TC";
static FONT_READY: OnceLock<Result<(), &'static str>> = OnceLock::new();

fn register_chart_font() -> Result<(), &'static str> {
    *FONT_READY.get_or_init(|| {
        plotters::style::register_font(
            CHART_FONT,
            FontStyle::Normal,
            include_bytes!("../../assets/fonts/NotoSansTC.ttf"),
        )
        .map_err(|_| "Unable to register bundled chart font")
    })
}

use crate::{
    commands::presentation::presentation,
    http::datasets::{DatasetResponse, Endpoint},
    logger,
};

pub fn shorten(text: &str, limit: usize) -> String {
    let text = text
        .replace(['`', '*', '_', '~', '|'], "")
        .replace('@', "＠");
    let mut result: String = text.chars().take(limit).collect();
    if text.chars().count() > limit {
        result.push('…');
    }
    result
}

pub fn image_key(
    dataset: &str,
    endpoint: Endpoint,
    fields: &[(&'static str, &'static str, &'static str)],
) -> Option<&'static str> {
    if matches!(endpoint, Endpoint::Sites) {
        None
    } else if fields.iter().any(|(key, _, _)| *key == "image_url") {
        Some("image_url")
    } else if matches!(
        dataset,
        "radar_image" | "satellite_image" | "radar_layer" | "cloud_layer" | "wind_layer"
    ) {
        Some("url")
    } else {
        None
    }
}

pub fn display_value(value: &Value) -> Option<String> {
    match value {
        Value::Null => None,
        Value::String(s) if s.trim().is_empty() => None,
        Value::String(s) => Some(shorten(s, 100)),
        Value::Bool(b) => Some(if *b { "是" } else { "否" }.to_owned()),
        Value::Number(n) => Some(n.to_string()),
        _ => None,
    }
}

pub fn generated_chart(
    embed: &CreateEmbed,
    dataset: &str,
    endpoint: Endpoint,
    response: &DatasetResponse<Value>,
    page: u32,
) -> Result<Option<CreateAttachment>, Box<dyn std::error::Error>> {
    if matches!(endpoint, Endpoint::Sites) || page == 0 {
        logger::debug!(
            "chart skipped: dataset={dataset} endpoint={} page={page} reason=sites_or_invalid_page",
            endpoint.as_str()
        );
        return Ok(None);
    }
    let embed_value = serde_json::to_value(embed)?;
    if embed_value.pointer("/image/url").is_some() {
        logger::debug!("chart skipped: dataset={dataset} page={page} reason=existing_image");
        return Ok(None);
    }

    let info = presentation(dataset);
    let fields = info.fields;
    let Some(rows) = response.body["data"].as_array() else {
        logger::debug!("chart skipped: dataset={dataset} page={page} reason=data_not_array");
        return Ok(None);
    };
    let page_size = if image_key(dataset, endpoint, info.fields).is_some() {
        1
    } else {
        3
    };
    let start = (page as usize - 1).saturating_mul(page_size);
    let shown_rows: Vec<_> = rows.iter().skip(start).take(page_size).collect();

    let Some((label, unit, points)) = fields.iter().find_map(|(key, label, unit)| {
        // Dimensionless indices are measurements too; do not fall back to IDs/codes.
        if (unit.is_empty() && !matches!(*key, "aqi" | "uvi"))
            || matches!(*key, "lat" | "lon" | "latitude" | "longitude")
        {
            return None;
        }
        let points: Vec<_> = shown_rows
            .iter()
            .enumerate()
            .filter_map(|(index, row)| {
                let value = row.get(*key)?;
                let value = match value {
                    Value::Number(number) => number.as_f64()?,
                    Value::String(text) => text.trim().parse().ok()?,
                    _ => return None,
                };
                if !value.is_finite() {
                    return None;
                }
                let label = [
                    "name",
                    "station_name",
                    "site_name",
                    "county_name",
                    "station_id",
                    "site_id",
                    "observed_at",
                    "starts_at",
                    "valid_at",
                ]
                .iter()
                .find_map(|name| row.get(*name).and_then(display_value))
                .unwrap_or_else(|| format!("第{}筆", start + index + 1));
                Some((shorten(&label, 12), value))
            })
            .collect();
        (!points.is_empty()).then_some((*label, *unit, points))
    }) else {
        logger::debug!(
            "chart skipped: dataset={dataset} page={page} total_rows={} shown_rows={} reason=no_numeric_measurement",
            rows.len(),
            shown_rows.len()
        );
        return Ok(None);
    };

    let width = 1200;
    register_chart_font().map_err(std::io::Error::other)?;
    let height = 630;
    let mut pixels = vec![255; width * height * 3];
    {
        let root = BitMapBackend::with_buffer(&mut pixels, (width as u32, height as u32))
            .into_drawing_area();
        root.fill(&RGBColor(248, 250, 252))?;
        let min_value = points
            .iter()
            .map(|(_, value)| *value)
            .fold(f64::INFINITY, f64::min);
        let max_value = points
            .iter()
            .map(|(_, value)| *value)
            .fold(f64::NEG_INFINITY, f64::max);
        let padding = ((max_value - min_value) * 0.1).max(1.0);
        let y_min = if min_value >= 0.0 {
            0.0
        } else {
            min_value - padding
        };
        let y_max = max_value.max(0.0) + padding;
        let label = label.split('（').next().unwrap_or(label);
        let axis_title = if unit.is_empty() {
            label.to_owned()
        } else {
            format!("{label}（{unit}）")
        };
        let chart_title = format!("{}｜{axis_title}", info.title);
        let labels: Vec<_> = points.iter().map(|(label, _)| label.clone()).collect();
        let font = CHART_FONT;
        let mut chart = ChartBuilder::on(&root)
            .caption(chart_title, (font, 28))
            .margin(20)
            .x_label_area_size(55)
            .y_label_area_size(75)
            .build_cartesian_2d((0..points.len()).into_segmented(), y_min..y_max)?;

        chart
            .configure_mesh()
            .disable_x_mesh()
            .label_style((font, 20))
            .axis_desc_style((font, 22))
            .x_labels(points.len())
            .x_label_formatter(&|index| match index {
                SegmentValue::CenterOf(index) => labels.get(*index).cloned().unwrap_or_default(),
                _ => String::new(),
            })
            .y_desc(axis_title)
            .draw()?;
        chart.draw_series(
            Histogram::vertical(&chart)
                .style(RGBColor(52, 152, 219).filled())
                .margin(45)
                .data(
                    points
                        .iter()
                        .enumerate()
                        .map(|(index, (_, value))| (index, *value)),
                ),
        )?;
        chart.draw_series(points.iter().enumerate().map(|(index, (_, value))| {
            Text::new(
                format!("{value:.2}"),
                (SegmentValue::CenterOf(index), *value),
                (font, 20).into_font().color(&RGBColor(30, 41, 59)),
            )
        }))?;
        root.present()?;
    }

    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, width as u32, height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(&pixels)?;
    drop(writer);
    Ok(Some(CreateAttachment::bytes(bytes, "dataset-chart.png")))
}
