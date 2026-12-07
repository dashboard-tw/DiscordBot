//! Canvas size, colours, text sizes and anchors shared by every layout.

use plotters::prelude::*;
use plotters::style::text_anchor::{HPos, Pos, VPos};

/// Output size; drawing happens at `SS` times this and is averaged down for smooth edges.
pub const WIDTH: u32 = 1200;
pub const HEIGHT: u32 = 675;
pub(super) const SS: i32 = 2;

pub(super) const BACKGROUND: RGBColor = RGBColor(40, 42, 44);
pub(super) const TEXT: RGBColor = RGBColor(242, 242, 243);
pub(super) const MUTED: RGBColor = RGBColor(160, 162, 168);
pub(super) const GRID: RGBColor = RGBColor(64, 66, 70);
pub(super) const INSET: RGBColor = RGBColor(52, 54, 57);
pub(super) const GRID_TEXT: RGBColor = RGBColor(96, 99, 104);

pub(super) const LEFT: Pos = Pos {
    h_pos: HPos::Left,
    v_pos: VPos::Top,
};
pub(super) const LEFT_CENTER: Pos = Pos {
    h_pos: HPos::Left,
    v_pos: VPos::Center,
};
pub(super) const RIGHT_CENTER: Pos = Pos {
    h_pos: HPos::Right,
    v_pos: VPos::Center,
};

// Discord shows a 1200 px chart at about 550 px, so nothing here is drawn smaller than 22 px.
pub(super) const MARGIN: i32 = 48;
pub(super) const TITLE_SIZE: i32 = 46;
pub(super) const BODY_SIZE: i32 = 28;
pub(super) const SMALL_SIZE: i32 = 23;
