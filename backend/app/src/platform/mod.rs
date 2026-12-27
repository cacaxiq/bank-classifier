//! Composition root and everything that is not a bounded context.

pub(crate) mod application;
#[cfg(feature = "test-support")]
pub mod contract;
pub(crate) mod files;
pub(crate) mod http;
mod interface;
mod journal;
pub mod logging;
mod migrations;
mod protection;
mod refusal_text;
mod session;
pub mod settings;
mod startup;
mod stop;
pub mod store;
mod token;
mod window;

pub use startup::run;
#[cfg(feature = "test-support")]
pub(crate) use startup::{prepare, run_with, Prepared};
#[cfg(feature = "test-support")]
pub(crate) use window::Window;
