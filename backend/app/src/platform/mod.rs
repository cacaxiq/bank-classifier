//! Composition root and everything that is not a bounded context.

pub(crate) mod application;
#[cfg(feature = "test-support")]
pub mod contract;
mod files;
pub(crate) mod http;
mod interface;
pub mod logging;
mod migrations;
mod protection;
mod refusal_text;
mod session;
pub mod settings;
mod startup;
pub mod store;
mod token;

pub use startup::run;
#[cfg(feature = "test-support")]
pub(crate) use startup::{prepare, run_with, Prepared};
