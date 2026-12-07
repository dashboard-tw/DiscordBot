//! Everything the bot knows about dashboard.tw, without any Discord code: configuration,
//! authentication, the REST API, the dataset cache and the generated data models.

pub mod api;
pub mod auth;
pub mod cache;
pub mod config;
pub mod datasets;
pub mod http;
pub mod image;
pub mod logger;
pub mod models;
pub mod presentation;
pub mod schema;

mod error;

pub use error::Error;
