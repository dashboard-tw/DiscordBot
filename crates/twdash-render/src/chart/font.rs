//! The bundled Noto Sans TC, registered with plotters once.

use plotters::prelude::*;
use std::sync::OnceLock;

pub(super) const CHART_FONT: &str = "Twdash Noto Sans TC";
pub(super) static FONT_READY: OnceLock<Result<(), &'static str>> = OnceLock::new();

pub(super) fn register_chart_font() -> Result<(), &'static str> {
    *FONT_READY.get_or_init(|| {
        plotters::style::register_font(
            CHART_FONT,
            FontStyle::Normal,
            include_bytes!("../../assets/fonts/NotoSansTC.ttf"),
        )
        .map_err(|_| "Unable to register bundled chart font")
    })
}
