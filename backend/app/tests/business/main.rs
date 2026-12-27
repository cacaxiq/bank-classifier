//! Business tests: one module per story or technical spec, through the real
//! HTTP adapter. The application is built only by `bank_classifier::testing`.

mod process;
mod sp001_contract;
mod sp001_logging;
mod sp001_protection;
mod sp001_startup;
mod sp002_api;
mod sp002_startup;
mod sp002_store;
mod sp003_import;
mod sp003_private;
mod sp003_real_samples;
mod sp003_upload;
mod sp004_categorize;
mod sp004_contract;
mod sp004_figures;
mod sp004_performance;
mod sp004_safe_import;
mod sp006_contract;
mod sp006_performance;
mod sp006_rules;
mod sp010_contract;
mod sp010_order;
mod sp010_performance;
mod sp010_rules;
mod sp015_limits;
mod sp015_refusals;
mod sp015_store;
mod sp016_imports;
mod sp016_private;
