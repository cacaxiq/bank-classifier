//! Domain and application layers of Bank Classifier.
//!
//! This crate may depend only on time, thiserror and unicode-normalization,
//! so the domain cannot reach the HTTP, store or file-reader libraries.
#![forbid(unsafe_code)]

pub mod categorization;
pub mod datacontrol;
pub mod events;
pub mod importing;
pub mod ports;
pub mod reporting;
pub mod shared;
