//! Bank Classifier: adapters and composition root.
//!
//! The foundation holds only `platform`: settings, start-up, request
//! protection, logging and the embedded interface. The contexts
//! (importing, categorization, reporting, datacontrol) arrive with their specs.
#![forbid(unsafe_code)]

pub mod platform;

#[cfg(feature = "test-support")]
pub mod testing;
