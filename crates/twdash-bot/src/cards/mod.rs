//! Dataset replies as interactive Components V2 cards.
//!
//! The card state lives in each component's `custom_id`, so buttons and menus keep working
//! after a restart. Action rows sit at the top level, outside the container: serenity 0.12
//! skips top-level components it does not know (containers) but still parses action rows,
//! so component interactions on these messages reach the event handler.

mod detail;
mod error;
mod interaction;
mod list;
mod markup;
mod render;
mod rows;
mod state;
mod text;
mod theme;

pub use detail::build_detail;
pub use error::build_error;
pub use interaction::{handle_component, send_dataset};
pub use list::{Extras, build_view};
pub use render::{CachedChart, ChartKey, Rendered, attach_sites, render};
pub use rows::row_image;
pub use state::State;
pub use theme::{ACCENT, ERROR_ACCENT};

#[cfg(test)]
mod tests;
