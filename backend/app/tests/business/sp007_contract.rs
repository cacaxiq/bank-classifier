//! SP-007, "Contracts and data" (T-055): importing without a mapping.

use axum::http::StatusCode;
use bank_classifier::testing::statements::Statement;

use crate::sp001_protection::assert_problem;
use crate::sp003_import::{Importing, IMPORT};

// Behavior 3
#[tokio::test]
async fn sp007_an_account_without_a_mapping_needs_one_to_import() {
    let app = Importing::start().await;
    let file = Statement::checking().movement("05-03-2026", "LOJA", -100);
    let refused = app.send(IMPORT, file.exported(), None).await;
    let status = StatusCode::UNPROCESSABLE_ENTITY;
    assert_problem(&refused, status, "mapping_required");
    app.assert_nothing_stored();
}
