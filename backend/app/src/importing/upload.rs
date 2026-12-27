//! Receiving a statement file (SP-003, Behavior 1). It is measured while it
//! arrives, held in memory only and dropped with the request.

use axum::extract::multipart::{Field, Multipart, MultipartError};
use axum::extract::{FromRequest, Request};
use axum::http::header::CONTENT_LENGTH;
use axum::http::StatusCode;
use bank_classifier_core::importing::clean_file_name;

use crate::platform::http::{ApiError, ProblemCode};
use crate::platform::logging::Cause;
use crate::platform::settings::StatementLimits;

const MAX_PARTS: usize = 5;
pub const MAX_MAPPING_BYTES: usize = 4 * 1024;

/// The parts of the request, before anything in them is judged.
pub struct Upload {
    pub account_id: String,
    pub file: Vec<u8>,
    pub file_name: String,
    /// Absent when it was not sent or is empty. Cut just after the limit.
    pub mapping: Option<Vec<u8>>,
    /// The line that the person chose as the header.
    pub header_row: Option<u32>,
    /// The person confirmed that a file is mostly money in.
    pub money_in_confirmed: bool,
    /// The person confirmed the account of a file that is in another one.
    pub other_account_confirmed: bool,
}

pub async fn receive(request: Request, limits: &StatementLimits) -> Result<Upload, ApiError> {
    let declared = request
        .headers()
        .get(CONTENT_LENGTH)
        .and_then(|length| length.to_str().ok()?.parse::<usize>().ok());
    if declared.is_some_and(|length| length > limits.request_bytes()) {
        return Err(too_large());
    }
    let mut parts = Multipart::from_request(request, &())
        .await
        .map_err(|_| unreadable())?;

    let mut account_id = None;
    let mut file = None;
    let mut mapping = None;
    let mut header_row = None;
    let mut money_in_confirmed = None;
    let mut other_account_confirmed = None;
    let mut count = 0;
    // The size is judged first, so what is wrong with the parts is told only
    // when all of them have arrived.
    let mut flaw = None;
    while let Some(part) = parts.next_field().await.map_err(refusal)? {
        count += 1;
        if count > MAX_PARTS {
            flaw = flaw.or(Some(Cause::TooManyParts));
        }
        let name = part.name().unwrap_or_default().to_string();
        let repeated = match name.as_str() {
            "account_id" => account_id
                .replace(read(part, usize::MAX).await?.0)
                .is_some(),
            "file" => {
                let file_name = clean_file_name(part.file_name().unwrap_or_default());
                let (content, too_long) = read(part, limits.file_bytes).await?;
                if too_long {
                    return Err(too_large());
                }
                file.replace((content, file_name)).is_some()
            }
            "mapping" => mapping
                .replace(read(part, MAX_MAPPING_BYTES).await?.0)
                .is_some(),
            "header_row" => {
                let row = line_number(&read(part, "4294967295".len()).await?.0);
                if row.is_none() {
                    flaw = flaw.or(Some(Cause::ValidationFailed));
                }
                header_row.replace(row).is_some()
            }
            "money_in_confirmed" | "other_account_confirmed" => {
                let confirmed = match read(part, "false".len()).await?.0.as_slice() {
                    b"true" => true,
                    b"false" => false,
                    _ => {
                        flaw = flaw.or(Some(Cause::ValidationFailed));
                        false
                    }
                };
                let answer = match name.as_str() {
                    "money_in_confirmed" => &mut money_in_confirmed,
                    _ => &mut other_account_confirmed,
                };
                answer.replace(confirmed).is_some()
            }
            _ => {
                read(part, 0).await?;
                false
            }
        };
        if repeated {
            flaw = flaw.or(Some(Cause::PartRepeated));
        }
    }

    if let Some(cause) = flaw {
        return Err(parts_invalid(cause));
    }
    let (Some(account_id), Some((file, file_name))) = (account_id, file) else {
        return Err(parts_invalid(Cause::PartMissing));
    };
    Ok(Upload {
        // Text that is not valid names no account.
        account_id: String::from_utf8_lossy(&account_id).into_owned(),
        file,
        file_name,
        mapping: mapping.filter(|text| !text.is_empty()),
        header_row: header_row.flatten(),
        money_in_confirmed: money_in_confirmed.unwrap_or(false),
        other_account_confirmed: other_account_confirmed.unwrap_or(false),
    })
}

/// From 1, in digits only.
fn line_number(text: &[u8]) -> Option<u32> {
    let digits = text.iter().all(u8::is_ascii_digit);
    let number = std::str::from_utf8(text).ok()?.parse().ok()?;
    (digits && number > 0).then_some(number)
}

/// Reads a part to its end and keeps its content up to one byte over the
/// limit; also tells whether it is over.
async fn read(mut part: Field<'_>, limit: usize) -> Result<(Vec<u8>, bool), ApiError> {
    let keep = limit.saturating_add(1);
    let mut content = Vec::new();
    while let Some(chunk) = part.chunk().await.map_err(refusal)? {
        let room = keep - content.len();
        content.extend_from_slice(&chunk[..chunk.len().min(room)]);
    }
    let too_long = content.len() > limit;
    Ok((content, too_long))
}

/// The message of the library may quote what was sent, so it goes nowhere.
fn refusal(error: MultipartError) -> ApiError {
    if error.status() == StatusCode::PAYLOAD_TOO_LARGE {
        too_large()
    } else {
        unreadable()
    }
}

fn too_large() -> ApiError {
    ApiError::file_too_large(Cause::FileTooLarge)
}

fn unreadable() -> ApiError {
    parts_invalid(Cause::BodyUnreadable)
}

fn parts_invalid(cause: Cause) -> ApiError {
    ApiError::unprocessable(ProblemCode::ValidationFailed, cause)
}
