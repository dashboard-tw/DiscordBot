//! Turns raw dataset values into short, readable Discord text.

mod number;
mod text;
mod time;
mod title;
mod value;

pub use number::format_number;
pub use text::{clean, width};
pub use time::{discord_time, parse_timestamp};
pub use title::row_title;
pub use twdash_core::schema::{COUNTIES, Field, Kind, county_name, field};
pub use value::{format_value, plain_value};

#[cfg(test)]
mod tests;
