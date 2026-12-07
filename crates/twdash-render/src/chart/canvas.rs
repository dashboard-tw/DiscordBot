//! Drawing primitives on the supersampled bitmap.

use plotters::prelude::*;
use plotters::style::text_anchor::Pos;

use super::{font::CHART_FONT, style::SS};
use crate::format;

pub(super) type Area<'a> = DrawingArea<BitMapBackend<'a>, plotters::coord::Shift>;
pub(super) type Drawn = Result<(), Box<dyn std::error::Error>>;

pub(super) fn rgb((r, g, b): (u8, u8, u8)) -> RGBColor {
    RGBColor(r, g, b)
}

pub(super) fn s(v: i32) -> i32 {
    v * SS
}

pub(super) fn text(
    area: &Area,
    content: &str,
    (x, y): (i32, i32),
    size: i32,
    color: RGBColor,
    pos: Pos,
) -> Drawn {
    let style = TextStyle::from((CHART_FONT, f64::from(s(size))))
        .color(&color)
        .pos(pos);
    area.draw(&Text::new(content.to_owned(), (s(x), s(y)), style))?;
    Ok(())
}

pub(super) fn rect(
    area: &Area,
    (x0, y0): (i32, i32),
    (x1, y1): (i32, i32),
    color: RGBColor,
) -> Drawn {
    area.draw(&Rectangle::new(
        [(s(x0), s(y0)), (s(x1), s(y1))],
        color.filled(),
    ))?;
    Ok(())
}

pub(super) fn value_text(value: f64, unit: &str) -> String {
    let v = format::format_number(value, "");
    match unit {
        "" => v,
        "%" | "°C" | "℃" => format!("{v}{unit}"),
        _ => format!("{v} {unit}"),
    }
}

/// `label` cut to `max_width` (CJK counts double), with an ellipsis when cut.
pub(super) fn fit(label: &str, max_width: usize) -> String {
    let mut out = String::new();
    for c in label.chars() {
        if format::width(&out) + format::width(&c.to_string()) > max_width {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}
