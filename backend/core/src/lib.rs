//! Domain and application layers of Bank Classifier.
//!
//! Empty in the foundation: the shared kernel and the contexts arrive with
//! the first specs that need them. This crate may depend only on chrono,
//! thiserror and unicode-normalization, so the domain cannot reach the HTTP,
//! store or file-reader libraries.
#![forbid(unsafe_code)]
