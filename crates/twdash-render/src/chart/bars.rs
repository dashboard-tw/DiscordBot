//! Ranked horizontal bars.

use super::{
    canvas::{Area, Drawn, fit, rect, rgb, text, value_text},
    spec::ChartSpec,
    style::{BODY_SIZE, HEIGHT, LEFT_CENTER, MARGIN, RIGHT_CENTER, TEXT, WIDTH},
};
use crate::format;
use crate::levels::{self, SERIES};

pub(super) fn draw_bars(area: &Area, spec: &ChartSpec, items: &[(String, f64)]) -> Drawn {
    let (top, bottom) = (150, HEIGHT as i32 - 30);
    let longest = items
        .iter()
        .map(|(l, _)| format::width(&fit(l, 20)))
        .max()
        .unwrap_or(4) as i32;
    let bar_x = MARGIN + longest * BODY_SIZE / 2 + 20;
    let right = WIDTH as i32 - MARGIN - 150;
    let max = items
        .iter()
        .map(|(_, v)| v.abs())
        .fold(0.0, f64::max)
        .max(f64::MIN_POSITIVE);
    let row = ((bottom - top) / items.len().max(1) as i32).min(70);
    for (i, (label, value)) in items.iter().enumerate() {
        let center = top + i as i32 * row + row / 2;
        let color = levels::level_of(&spec.levels, *value).map_or(rgb(SERIES[0]), |l| rgb(l.color));
        let len = ((value.abs() / max) * f64::from(right - bar_x)).round() as i32;
        rect(
            area,
            (bar_x, center - row / 5),
            (bar_x + len.max(4), center + row / 5),
            color,
        )?;
        text(
            area,
            &fit(label, 20),
            (bar_x - 20, center),
            BODY_SIZE,
            TEXT,
            RIGHT_CENTER,
        )?;
        text(
            area,
            &value_text(*value, &spec.unit),
            (bar_x + len.max(4) + 14, center),
            BODY_SIZE,
            TEXT,
            LEFT_CENTER,
        )?;
    }
    Ok(())
}
