//! County choropleth map.

use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};
use std::collections::HashMap;
use std::sync::OnceLock;

use super::{
    canvas::{Area, Drawn, rect, rgb, text, value_text},
    frame::legend,
    plan::one_decimal,
    spec::ChartSpec,
    style::{
        BACKGROUND, BODY_SIZE, INSET, LEFT, LEFT_CENTER, MARGIN, MUTED, RIGHT_CENTER, SMALL_SIZE,
        SS, TEXT, WIDTH,
    },
};
use crate::format::{self, county_name};
use crate::levels;

pub(super) type Rings = Vec<Vec<(f64, f64)>>;

pub(super) fn counties() -> &'static HashMap<String, Rings> {
    static GEO: OnceLock<HashMap<String, Rings>> = OnceLock::new();
    GEO.get_or_init(|| {
        let raw: HashMap<String, Vec<Vec<[f64; 2]>>> =
            serde_json::from_str(include_str!("../../assets/geo/counties.json"))
                .unwrap_or_default();
        raw.into_iter()
            .map(|(code, rings)| {
                (
                    code,
                    rings
                        .into_iter()
                        .map(|r| r.into_iter().map(|[x, y]| (x, y)).collect())
                        .collect(),
                )
            })
            .collect()
    })
}

/// Maps longitude/latitude into a pixel box (x, y, width, height) keeping the aspect ratio.
pub(super) struct Projection {
    lon0: f64,
    lat1: f64,
    cos: f64,
    k: f64,
    x: f64,
    y: f64,
}

impl Projection {
    fn fit(bounds: (f64, f64, f64, f64), (x, y, w, h): (f64, f64, f64, f64)) -> Self {
        let (lon0, lat0, lon1, lat1) = bounds;
        let cos = ((lat0 + lat1) / 2.0).to_radians().cos();
        let span_x = ((lon1 - lon0) * cos).max(1e-9);
        let span_y = (lat1 - lat0).max(1e-9);
        let k = (w / span_x).min(h / span_y);
        Self {
            lon0,
            lat1,
            cos,
            k,
            x: x + (w - span_x * k) / 2.0,
            y: y + (h - span_y * k) / 2.0,
        }
    }

    fn point(&self, (lon, lat): (f64, f64)) -> (i32, i32) {
        let px = self.x + (lon - self.lon0) * self.cos * self.k;
        let py = self.y + (self.lat1 - lat) * self.k;
        (
            (px * f64::from(SS)).round() as i32,
            (py * f64::from(SS)).round() as i32,
        )
    }
}

pub(super) fn draw_region(
    area: &Area,
    codes: &[&str],
    fills: &HashMap<&str, RGBColor>,
    frame: (f64, f64, f64, f64),
) -> Drawn {
    let geo = counties();
    let rings: Vec<&Vec<(f64, f64)>> = codes.iter().filter_map(|c| geo.get(*c)).flatten().collect();
    if rings.is_empty() {
        return Ok(());
    }
    let mut bounds = (f64::MAX, f64::MAX, f64::MIN, f64::MIN);
    for &(lon, lat) in rings.iter().flat_map(|r| r.iter()) {
        bounds = (
            bounds.0.min(lon),
            bounds.1.min(lat),
            bounds.2.max(lon),
            bounds.3.max(lat),
        );
    }
    let projection = Projection::fit(bounds, frame);
    for code in codes {
        let fill = fills.get(code).copied().unwrap_or(rgb(levels::EMPTY));
        for ring in geo.get(*code).into_iter().flatten() {
            let points: Vec<(i32, i32)> = ring.iter().map(|p| projection.point(*p)).collect();
            area.draw(&Polygon::new(points.clone(), fill.filled()))?;
            area.draw(&PathElement::new(
                points,
                BACKGROUND.stroke_width(SS as u32),
            ))?;
        }
    }
    Ok(())
}

pub(super) fn draw_map(area: &Area, spec: &ChartSpec, values: &[(String, f64)]) -> Drawn {
    let fills: HashMap<&str, RGBColor> = values
        .iter()
        .filter_map(|(code, v)| {
            levels::level_of(&spec.levels, *v).map(|l| (code.as_str(), rgb(l.color)))
        })
        .collect();
    let main: Vec<&str> = format::COUNTIES
        .iter()
        .map(|(_, code)| *code)
        .filter(|c| !matches!(*c, "09020" | "09007"))
        .collect();
    // Left: the average, then Kinmen and Matsu in their own frames.
    let average =
        one_decimal(values.iter().map(|(_, v)| v).sum::<f64>() / values.len().max(1) as f64);
    text(area, "全國平均", (MARGIN, 160), SMALL_SIZE, MUTED, LEFT)?;
    text(
        area,
        &value_text(average, &spec.unit),
        (MARGIN, 190),
        44,
        TEXT,
        LEFT,
    )?;
    for (i, (code, name)) in [("09020", "金門"), ("09007", "連江")].iter().enumerate() {
        let top = 272 + i as i32 * 186;
        rect(area, (MARGIN, top), (MARGIN + 170, top + 170), INSET)?;
        text(area, name, (MARGIN + 14, top + 12), SMALL_SIZE, TEXT, LEFT)?;
        if let Some((_, v)) = values.iter().find(|(c, _)| c == code) {
            text(
                area,
                &value_text(*v, &spec.unit),
                (MARGIN + 156, top + 12),
                SMALL_SIZE,
                MUTED,
                Pos {
                    h_pos: HPos::Right,
                    v_pos: VPos::Top,
                },
            )?;
        }
        draw_region(
            area,
            &[code],
            &fills,
            (
                f64::from(MARGIN) + 20.0,
                f64::from(top) + 52.0,
                130.0,
                104.0,
            ),
        )?;
    }
    // Centre: the main island, as large as the frame allows.
    draw_region(area, &main, &fills, (250.0, 150.0, 330.0, 505.0))?;

    // Right: the top five with bars, then the colour key.
    let (x0, x1) = (640, WIDTH as i32 - MARGIN);
    let mut ranked: Vec<_> = values.iter().collect();
    ranked.sort_by(|a, b| b.1.total_cmp(&a.1));
    text(area, "前五名", (x0, 160), SMALL_SIZE, MUTED, LEFT)?;
    let max = ranked
        .iter()
        .map(|(_, v)| v.abs())
        .fold(0.0, f64::max)
        .max(f64::MIN_POSITIVE);
    for (i, (code, v)) in ranked.iter().take(5).enumerate() {
        let y = 214 + i as i32 * 66;
        let color = fills
            .get(code.as_str())
            .copied()
            .unwrap_or(rgb(levels::EMPTY));
        text(
            area,
            county_name(code).unwrap_or(code),
            (x0, y),
            BODY_SIZE,
            TEXT,
            LEFT_CENTER,
        )?;
        text(
            area,
            &value_text(*v, &spec.unit),
            (x1, y),
            BODY_SIZE,
            TEXT,
            RIGHT_CENTER,
        )?;
        rect(area, (x0, y + 22), (x1, y + 30), INSET)?;
        let len = ((v.abs() / max) * f64::from(x1 - x0)).round() as i32;
        rect(area, (x0, y + 22), (x0 + len.max(4), y + 30), color)?;
    }
    legend(area, &spec.levels, (x0, 568), x1 - x0)?;
    Ok(())
}
