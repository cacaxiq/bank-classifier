//! The OpenAPI document, generated from the code for the contract test only.
//! It is compiled with the `test-support` feature and never served.

use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi, ToResponse};

use super::http::{self, Health, HealthStatus, Problem, ProblemCode};
use crate::categorization::{http as categorization, rules_http as rules};
use crate::datacontrol::http as datacontrol;
use crate::importing::{history_http as history, http as importing, imports_http as imports};
use crate::reporting::http as reporting;

/// Name of the bearer scheme in the document.
const STARTUP_TOKEN: &str = "startupToken";

#[derive(ToResponse)]
#[response(description = "Error", content_type = "application/problem+json")]
pub struct ProblemResponse(
    #[expect(dead_code, reason = "only its type is read, by the derive")] Problem,
);

struct StartupTokenScheme;

impl Modify for StartupTokenScheme {
    fn modify(&self, document: &mut utoipa::openapi::OpenApi) {
        let components = document.components.get_or_insert_with(Default::default);
        components.add_security_scheme(
            STARTUP_TOKEN,
            SecurityScheme::Http(
                HttpBuilder::new()
                    .scheme(HttpAuthScheme::Bearer)
                    .description(Some(
                        "The token generated when the process started (ADR 0010)",
                    ))
                    .build(),
            ),
        );
    }
}

#[derive(OpenApi)]
#[openapi(
    info(
        title = "Bank Classifier API",
        description = "The local API of the product. Generated from the code; see backend/app/tests/business/sp001_contract.rs.",
        version = "1.0.0"
    ),
    servers((url = "/api")),
    paths(
        http::health,
        http::session,
        importing::list_accounts,
        importing::create_account,
        importing::delete_account,
        imports::preview_statement_file,
        imports::import_statement_file,
        history::list_imports,
        history::delete_import,
        categorization::list_categories,
        categorization::create_category,
        categorization::change_category,
        categorization::delete_category,
        rules::correct_category,
        rules::preview_rule,
        rules::list_rules,
        rules::create_rule,
        rules::change_rule,
        rules::delete_rule,
        reporting::list_transactions,
        reporting::list_months_with_data,
        reporting::get_summary,
        reporting::get_evolution,
        reporting::list_groups,
        datacontrol::get_storage_location,
        datacontrol::delete_all_data
    ),
    components(
        schemas(
            Problem,
            ProblemCode,
            Health,
            HealthStatus,
            importing::Account,
            importing::AccountInput,
            importing::AccountType,
            imports::StatementUpload,
            imports::ColumnMapping,
            imports::AmountMode,
            imports::ImportPreview,
            imports::FileKind,
            imports::HeaderCandidate,
            imports::SheetRead,
            imports::MappingNotRemembered,
            imports::FoundInOtherAccount,
            imports::InterpretedRow,
            imports::Direction,
            imports::RejectReason,
            imports::ImportResult,
            imports::Import,
            imports::RejectedRow,
            history::ImportPage,
            history::RemovedCount,
            categorization::Category,
            categorization::CategoryKind,
            categorization::ChosenCategoryKind,
            categorization::CategoryInput,
            categorization::CategoryChange,
            categorization::CategoryDeletion,
            categorization::RulesOfDeleted,
            rules::CorrectionInput,
            rules::Correction,
            rules::RuleProposal,
            rules::RulePreviewInput,
            rules::RulePreview,
            rules::GroupAsked,
            rules::HeldBack,
            rules::RuleExample,
            rules::RuleInput,
            rules::Rule,
            rules::RuleOrigin,
            rules::RuleDirection,
            rules::RuleOutcome,
            rules::RulePage,
            rules::RuleChange,
            rules::RuleDeletion,
            rules::LeftByHand,
            reporting::Month,
            reporting::CountedAs,
            reporting::TransactionOrder,
            reporting::Transaction,
            reporting::AssignmentSource,
            reporting::TransactionPage,
            reporting::CategoryTotal,
            reporting::MovementTotals,
            reporting::OlderCardPayments,
            reporting::Group,
            reporting::GroupPage,
            reporting::AccountBehind,
            reporting::Summary,
            reporting::MonthsWithData,
            reporting::Evolution,
            reporting::EvolutionPoint,
            datacontrol::StorageLocation,
            datacontrol::DataDeletion,
            datacontrol::Confirmation
        ),
        responses(ProblemResponse)
    ),
    modifiers(&StartupTokenScheme),
    security(("startupToken" = []))
)]
struct Api;

/// The document as it is kept in `contracts/openapi.yaml`.
pub fn openapi_yaml() -> String {
    Api::openapi()
        .to_yaml()
        .expect("the generated document is plain data")
}

/// The parameters in the addresses of the document, path and query: operation, name and schema.
pub fn address_parameters() -> Vec<(String, String, serde_json::Value)> {
    let document = serde_json::to_value(Api::openapi()).expect("plain data");
    let mut found = Vec::new();
    for operations in document["paths"].as_object().into_iter().flatten() {
        for operation in operations.1.as_object().into_iter().flatten() {
            for parameter in operation.1["parameters"].as_array().into_iter().flatten() {
                let mut schema = parameter["schema"].clone();
                if let Some(name) = schema["$ref"].as_str().and_then(|it| it.rsplit('/').next()) {
                    schema = document["components"]["schemas"][name].clone();
                }
                let text = |value: &serde_json::Value| value.as_str().unwrap_or("").to_string();
                found.push((
                    text(&operation.1["operationId"]),
                    text(&parameter["name"]),
                    schema,
                ));
            }
        }
    }
    found
}

/// The paths of the document, with the `/api` base path in front.
pub fn documented_paths() -> Vec<String> {
    Api::openapi()
        .paths
        .paths
        .keys()
        .map(|path| format!("/api{path}"))
        .collect()
}
