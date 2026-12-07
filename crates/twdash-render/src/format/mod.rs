//! Turns raw dataset values into short, readable text.
//!
//! Nothing here knows about any chat markup: values come back as [`Formatted`] pieces that
//! say which parts are upstream text, so each front end can escape them its own way.

mod number;
mod text;
mod time;
mod title;
mod value;

pub use number::format_number;
pub use text::{truncate, width};
pub use time::parse_timestamp;
pub use title::row_title;
pub use twdash_core::schema::{COUNTIES, Field, Kind, county_name, field};
pub use value::{Formatted, Piece, format_parts, plain_value};

#[cfg(test)]
mod tests;
