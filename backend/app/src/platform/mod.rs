//! Composition root and everything that is not a bounded context.

#[cfg(feature = "test-support")]
pub mod contract;
mod http;
mod interface;
pub mod logging;
mod protection;
pub mod settings;
mod startup;
mod token;

#[cfg(feature = "test-support")]
pub(crate) use startup::prepare;
pub use startup::run;
