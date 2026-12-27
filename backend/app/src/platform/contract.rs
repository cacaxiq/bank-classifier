//! The OpenAPI document, generated from the code for the contract test only.
//! It is compiled with the `test-support` feature and never served.

use utoipa::openapi::security::{HttpAuthScheme, HttpBuilder, SecurityScheme};
use utoipa::{Modify, OpenApi, ToResponse};

use super::http::{self, Health, HealthStatus, Problem, ProblemCode};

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
    paths(http::health, http::session),
    components(
        schemas(Problem, ProblemCode, Health, HealthStatus),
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

/// The paths of the document, with the `/api` base path in front.
pub fn documented_paths() -> Vec<String> {
    Api::openapi()
        .paths
        .paths
        .keys()
        .map(|path| format!("/api{path}"))
        .collect()
}
