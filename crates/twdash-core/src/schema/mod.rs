//! What a dataset's fields are and how to read them, shared by the data, chart and bot crates.

mod county;
mod field;

pub use county::{COUNTIES, county_name};
pub use field::{Field, Kind, field};
