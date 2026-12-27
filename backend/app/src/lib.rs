//! Bank Classifier: adapters and composition root.
//!
//! `platform` holds settings, start-up, request protection, logging, the store
//! and the embedded interface. Each context has its own module with its HTTP
//! and store adapters; datacontrol arrives with its spec.
#![forbid(unsafe_code)]

mod categorization;
mod importing;
pub mod platform;
mod reporting;

#[cfg(feature = "test-support")]
pub mod testing;
