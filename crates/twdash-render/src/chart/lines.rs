//! Time series lines.

use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

use super::{
    canvas::{Area, Drawn, fit, rgb, s, text, value_text},
    spec::ChartSpec,
    style::{GRID, LEFT_CENTER, MARGIN, MUTED, RIGHT_CENTER, SMALL_SIZE, SS, TEXT, WIDTH},
};
use crate::format;
use crate::levels::SERIES;

pub(super) fn nice_step(range: f64, ticks: f64) -> f64 {
    let raw = (range / ticks).max(f64::MIN_POSITIVE);
    let magnitude = 10f64.powf(raw.log10().floor());
    let fraction = raw / magnitude;
    magnitude
        * if fraction <= 1.0 {
            1.0
        } else if fraction <= 2.0 {
            2.0
        } else if fraction <= 5.0 {
            5.0
        } else {
            10.0
        }
}

pub(super) fn draw_lines(
    area: &Area,
    spec: &ChartSpec,
    series: &[(String, Vec<(f64, String, f64)>)],
) -> Drawn {
    let (left, top, right, bottom) = (MARGIN + 70, 170, WIDTH as i32 - MARGIN - 40, 520);
    let points = || series.iter().flat_map(|(_, p)| p.iter());
    let (mut x0, mut x1) = (f64::MAX, f64::MIN);
    let (mut y0, mut y1) = (f64::MAX, f64::MIN);
    for (x, _, y) in points() {
        x0 = x0.min(*x);
        x1 = x1.max(*x);
        y0 = y0.min(*y);
        y1 = y1.max(*y);
    }
    if x1 <= x0 {
        x1 = x0 + 1.0;
    }
    let step = nice_step((y1 - y0).max(y1.abs() * 0.1).max(1e-9), 5.0);
    let (lo, hi) = (
        (y0 / step).floor() * step,
        ((y1 / step).ceil() * step).max((y0 / step).floor() * step + step),
    );
    let px = |x: f64| left as f64 + (x - x0) / (x1 - x0) * f64::from(right - left);
    let py = |y: f64| bottom as f64 - (y - lo) / (hi - lo) * f64::from(bottom - top);
    let mut tick = lo;
    while tick <= hi + step / 2.0 {
        let y = py(tick).round() as i32;
        area.draw(&PathElement::new(
            vec![(s(left), s(y)), (s(right), s(y))],
            GRID.stroke_width(SS as u32),
        ))?;
        text(
            area,
            &format::format_number(tick, ""),
            (left - 16, y),
            SMALL_SIZE,
            MUTED,
            RIGHT_CENTER,
        )?;
        tick += step;
    }
    if let Some((_, first)) = series.first() {
        let n = first.len();
        let mut indexes = vec![0, n / 2, n.saturating_sub(1)];
        indexes.dedup();
        for (j, index) in indexes.iter().enumerate() {
            if let Some((x, label, _)) = first.get(*index) {
                // Keep the first and last labels inside the plot instead of centred off its edge.
                let h_pos = match j {
                    0 => HPos::Left,
                    _ if j == indexes.len() - 1 => HPos::Right,
                    _ => HPos::Center,
                };
                let x = px(*x).round() as i32;
                text(
                    area,
                    label,
                    (x, bottom + 14),
                    SMALL_SIZE,
                    MUTED,
                    Pos {
                        h_pos,
                        v_pos: VPos::Top,
                    },
                )?;
            }
        }
    }
    for (i, (_, points)) in series.iter().enumerate() {
        let color = rgb(SERIES[i % SERIES.len()]);
        let path: Vec<(i32, i32)> = points
            .iter()
            .map(|(x, _, y)| {
                (
                    (px(*x) * f64::from(SS)).round() as i32,
                    (py(*y) * f64::from(SS)).round() as i32,
                )
            })
            .collect();
        area.draw(&PathElement::new(
            path.clone(),
            color.stroke_width(3 * SS as u32),
        ))?;
        if path.len() <= 60 {
            for p in path {
                area.draw(&Circle::new(p, 4 * SS, color.filled()))?;
            }
        }
    }
    // Legend: name and latest value, wrapping onto a second row.
    let (mut x, mut y) = (MARGIN, 596);
    for (i, (name, points)) in series.iter().enumerate() {
        let color = rgb(SERIES[i % SERIES.len()]);
        let last = points
            .last()
            .map(|(_, _, v)| value_text(*v, &spec.unit))
            .unwrap_or_default();
        let label = format!("{} {last}", fit(name, 14));
        let width = 28 + format::width(&label) as i32 * (SMALL_SIZE + 1) / 2 + 30;
        if x + width > WIDTH as i32 - MARGIN {
            if y > 596 {
                break;
            }
            (x, y) = (MARGIN, 640);
        }
        area.draw(&Circle::new((s(x + 10), s(y)), 9 * SS, color.filled()))?;
        text(area, &label, (x + 28, y), SMALL_SIZE + 1, TEXT, LEFT_CENTER)?;
        x += width;
    }
    Ok(())
}
