//! The parts every chart shares: title, subtitle, watermark and colour key.

use super::{
    canvas::{Area, Drawn, fit, rect, rgb, text},
    spec::ChartSpec,
    style::{
        GRID_TEXT, LEFT, LEFT_CENTER, MARGIN, MUTED, RIGHT_CENTER, SMALL_SIZE, TEXT, TITLE_SIZE,
        WIDTH,
    },
};
use crate::levels::Level;

/// Colour key as a grid of up to three columns.
pub(super) fn legend(area: &Area, levels: &[Level], (x, y): (i32, i32), width: i32) -> Drawn {
    let columns = 3;
    let column = width / columns;
    for (i, level) in levels.iter().take(9).enumerate() {
        let cx = x + (i as i32 % columns) * column;
        let cy = y + (i as i32 / columns) * 36;
        rect(area, (cx, cy - 10), (cx + 20, cy + 10), rgb(level.color))?;
        let room = ((column - 34) / (SMALL_SIZE / 2)).max(4) as usize;
        text(
            area,
            &fit(&level.label, room),
            (cx + 30, cy),
            SMALL_SIZE,
            MUTED,
            LEFT_CENTER,
        )?;
    }
    Ok(())
}

pub(super) fn header(area: &Area, spec: &ChartSpec) -> Drawn {
    // Full-width brackets leave a wide gap in this font; half-width ones read tighter.
    let title = spec.title.replace('（', " (").replace('）', ")");
    text(area, &fit(&title, 70), (MARGIN, 34), TITLE_SIZE, TEXT, LEFT)?;
    let measure = if spec.unit.is_empty() {
        spec.measure.clone()
    } else {
        format!("{} ({})", spec.measure, spec.unit)
    };
    let subtitle = if spec.subtitle.is_empty() {
        measure
    } else {
        format!("{measure}   |   {}", spec.subtitle)
    };
    text(
        area,
        &fit(&subtitle, 80),
        (MARGIN, 98),
        SMALL_SIZE + 2,
        MUTED,
        LEFT,
    )?;
    text(
        area,
        "dashboard.tw",
        (WIDTH as i32 - MARGIN, 58),
        22,
        GRID_TEXT,
        RIGHT_CENTER,
    )?;
    Ok(())
}
