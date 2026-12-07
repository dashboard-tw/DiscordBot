//! Dataset charts in dashboard.tw's style: county maps, ranked bars and time lines.
//!
//! [`plan`] picks what to draw from dataset rows; [`render`] draws it to a PNG.

mod bars;
mod canvas;
mod font;
mod frame;
mod lines;
mod map;
mod output;
mod plan;
mod spec;
mod style;

pub use output::render;
pub use plan::plan;
pub use spec::{ChartData, ChartKind, ChartOptions, ChartSpec};
pub use style::{HEIGHT, WIDTH};

#[cfg(test)]
mod tests;
