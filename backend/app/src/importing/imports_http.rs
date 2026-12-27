//! `/imports`: reading a statement file and importing it.

use std::time::Instant;

use axum::extract::{Request, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use bank_classifier_core::importing::{
    self, AccountReading, FindAccount, FindElsewhere, FoundElsewhere, ImportStatementFile,
    ImportStatementFileError, PreviewStatementFile, ReadStatementFile, StatementRefused,
    StatementUnreadable,
};
use bank_classifier_core::shared;
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use super::column_names::EmbeddedColumnNames;
use super::file_reader::{reader_of, StatementKind};
use super::spreadsheet_reader::Workbook;
use super::upload::{self, Upload, MAX_MAPPING_BYTES};
use crate::platform::application::{contained, date_text, instant_text, Application, Subscribers};
use crate::platform::http::{present, ApiError, ProblemCode};
use crate::platform::logging::{self, Cause, Event, Field};

pub fn routes() -> Router<Application> {
    Router::new()
        .route("/api/imports/preview", post(preview_statement_file))
        .route("/api/imports", post(import_statement_file))
}

// Only describes the request for the contract; `upload::receive` reads it.
#[cfg(feature = "test-support")]
#[derive(utoipa::ToSchema)]
#[expect(dead_code, reason = "only its type is read, by the derive")]
pub struct StatementUpload {
    account_id: String,
    /// CSV or Excel (`.xlsx`, `.xls`), at most 10 MB.
    #[schema(value_type = String, format = Binary)]
    file: Vec<u8>,
    /// JSON text of a ColumnMapping. Without it the remembered mapping of the
    /// account is used. To import, one of the two is required, and the one
    /// sent becomes the remembered one.
    #[schema(max_length = 4096, nullable = false)]
    mapping: Option<String>,
    /// To preview only, and without `mapping`, which has its own: the line that
    /// the person chose as the header, one of `header_candidates`. Any other is
    /// refused with `mapping_invalid`.
    #[schema(minimum = 1, nullable = false)]
    header_row: Option<u32>,
    /// To import only: the person confirmed a file that is mostly money in.
    /// Without it such a file is refused with `money_in_unconfirmed`.
    #[schema(nullable = false)]
    money_in_confirmed: Option<bool>,
    /// To import only: the person confirmed the account of a file whose rows
    /// are mostly in another one. Without it such a file is refused with
    /// `found_in_other_account`.
    #[schema(nullable = false)]
    other_account_confirmed: Option<bool>,
}

/// How the columns of the file are read. A column is named as in `columns` of
/// the preview.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(deny_unknown_fields)]
pub struct ColumnMapping {
    /// Line number of the header in the file; the lines above it are ignored.
    #[cfg_attr(feature = "test-support", schema(minimum = 1))]
    header_row: u32,
    #[cfg_attr(feature = "test-support", schema(max_length = 200))]
    date_column: String,
    #[cfg_attr(feature = "test-support", schema(max_length = 200))]
    description_column: String,
    amount_mode: AmountMode,
    /// With amount_mode `signed`, and only with it.
    #[cfg_attr(feature = "test-support", schema(max_length = 200, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    amount_column: Option<String>,
    /// With amount_mode `debit_credit`, and only with it: the column of the
    /// money out.
    #[cfg_attr(feature = "test-support", schema(max_length = 200, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    debit_column: Option<String>,
    /// With amount_mode `debit_credit`, and only with it: the column of the
    /// money in.
    #[cfg_attr(feature = "test-support", schema(max_length = 200, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    credit_column: Option<String>,
    /// Positive amounts in the file are money out: every amount changes sign
    /// when it is read. Absent when nobody has decided it: to import it is
    /// required, and without it the answer is `sign_required`. With
    /// amount_mode `debit_credit` it is always `false`.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(
        default,
        deserialize_with = "present",
        skip_serializing_if = "Option::is_none"
    )]
    positive_is_spending: Option<bool>,
}

/// One column with signed amounts, or one for the money out and another for the
/// money in.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum AmountMode {
    Signed,
    DebitCredit,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct ImportPreview {
    file_kind: FileKind,
    /// Line number of the header in the file.
    header_row: u32,
    /// The names of the columns, each different from the others.
    columns: Vec<String>,
    /// The first 10 rows as text. When the columns are known and they have no
    /// money out, or no money in, the first row of the file that has it comes
    /// after them: 12 rows at most, in the order of the file. A row has at least
    /// one cell per column, and more when the file has.
    sample_rows: Vec<Vec<String>>,
    /// Lines with content outside the table; their text is never returned.
    ignored_line_count: u32,
    /// A remembered mapping exists and a mapped column is missing.
    layout_changed: bool,
    /// Present when the account has one, also when another is sent. Its
    /// `header_row` is the line with its columns in this file; when the layout
    /// changed, the line in the last file it was sent with.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    remembered_mapping: Option<ColumnMapping>,
    /// Present when the names of the columns are recognised and no
    /// remembered mapping fits the file; or, when a mapping without
    /// `positive_is_spending` is sent, that one completed. For a credit card
    /// the sign comes from the amounts of the whole file, and is absent when
    /// they do not tell: see `sign_undecided`.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    proposed_mapping: Option<ColumnMapping>,
    /// The file does not show whether its positive amounts are spending: few
    /// rows, or no clear majority. Nothing is read until a mapping with
    /// `positive_is_spending` is sent.
    sign_undecided: bool,
    /// Why the mapping that applies will not be remembered with the import;
    /// one remembered before is then forgotten. Absent when it will be.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    mapping_not_remembered: Option<MappingNotRemembered>,
    /// Rows of the file are in another account and not in this one: three or
    /// more, or more than half of the file. Of several accounts, the one that
    /// has most.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    found_in_other_account: Option<FoundInOtherAccount>,
    /// How the rows of `sample_rows` will be read, one for one. Present when a
    /// mapping applies: the one sent, otherwise the remembered one that fits
    /// the file, otherwise the proposed one.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    interpreted_rows: Option<Vec<InterpretedRow>>,
    /// More than half of the amounts of the whole file that are not zero are
    /// money in, as the mapping that applies reads them, so the import needs
    /// `money_in_confirmed`. Present with `interpreted_rows`.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    mostly_money_in: Option<bool>,
    /// Rows of the whole file that can be read with the mapping that applies.
    /// Present with `interpreted_rows`; with 0 there is nothing to import.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    readable_row_count: Option<u32>,
    /// The lines that the person can choose as the header, in the order of the
    /// file; the current one is among them when it can be.
    #[cfg_attr(feature = "test-support", schema(max_items = 20))]
    header_candidates: Vec<HeaderCandidate>,
    /// Rows of the whole file that would be left out with the mapping that
    /// applies. Present with `interpreted_rows`, as `rejected_rows`.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    rejected_row_count: Option<u32>,
    /// The first of them, in the order of the file, as `ImportResult` tells
    /// them.
    #[cfg_attr(feature = "test-support", schema(max_items = 100, nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    rejected_rows: Option<Vec<RejectedRow>>,
    /// Absent for a CSV.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    sheet: Option<SheetRead>,
}

/// The sheet of a spreadsheet that was read: the first one that is visible.
#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct SheetRead {
    name: String,
    /// The other sheets that are visible and have content: none of them was
    /// read.
    unread_count: u32,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct HeaderCandidate {
    /// Line number in the file: what `header_row` takes.
    row_number: u32,
    /// Its cells as text, with every digit replaced by `•`.
    cells: Vec<String>,
}

/// A mapped column that cannot be recognised in another file: it has no name in
/// the header, or shares it with another column, or its name has digits or is
/// too long, like data and not like a name. Also `column_name_like_data` when
/// none of the names is one that is known for its column: they may be data.
#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub enum MappingNotRemembered {
    #[serde(rename = "column_without_name")]
    WithoutName,
    #[serde(rename = "column_name_repeated")]
    NameRepeated,
    #[serde(rename = "column_name_like_data")]
    NameLikeData,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct FoundInOtherAccount {
    account_id: String,
    account_name: String,
    /// Rows of the file that are in that account and not in this one.
    row_count: u32,
    /// All the rows of the file that can be read.
    file_row_count: u32,
    /// Three or more, and more than half of the file: the import needs
    /// `other_account_confirmed`. Otherwise it goes on without it.
    confirmation_required: bool,
    /// The import of that account that holds most of those rows; of two that
    /// hold as many, the newest.
    import_id: String,
    import_file_name: String,
    #[cfg_attr(feature = "test-support", schema(format = DateTime))]
    imported_at: String,
    /// How many of `row_count` came with that import: from 1 to all of them.
    #[cfg_attr(feature = "test-support", schema(minimum = 1))]
    import_row_count: u32,
    /// How many imports of that account hold any of those rows, this one
    /// included: more than one when each has a part of them.
    #[cfg_attr(feature = "test-support", schema(minimum = 1))]
    import_count: u32,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum FileKind {
    Csv,
    Xlsx,
    Xls,
}

/// Either `reject_reason`, or all the other fields.
#[derive(Debug, Default, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct InterpretedRow {
    /// Line number in the file.
    row_number: u32,
    #[cfg_attr(
        feature = "test-support",
        schema(nullable = false, format = Date)
    )]
    #[serde(skip_serializing_if = "Option::is_none")]
    movement_date: Option<String>,
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    description: Option<String>,
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    amount_cents: Option<i64>,
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    direction: Option<Direction>,
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    reject_reason: Option<RejectReason>,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    In,
    Out,
}

/// Why a row is not imported.
#[derive(Debug, Clone, Copy, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
#[serde(rename_all = "snake_case")]
pub enum RejectReason {
    DateUnreadable,
    AmountUnreadable,
    DescriptionMissing,
    DebitAndCreditBothFilled,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct ImportResult {
    import: Import,
    mapping_used: ColumnMapping,
    /// Why it was not remembered. Absent when it was.
    #[cfg_attr(feature = "test-support", schema(nullable = false))]
    #[serde(skip_serializing_if = "Option::is_none")]
    mapping_not_remembered: Option<MappingNotRemembered>,
    /// Told once and never stored.
    rejected_rows: Vec<RejectedRow>,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct Import {
    id: String,
    account_id: String,
    account_name: String,
    file_name: String,
    #[cfg_attr(feature = "test-support", schema(format = DateTime))]
    imported_at: String,
    added_count: u32,
    skipped_count: u32,
    rejected_count: u32,
    /// Transactions of this import that exist now.
    transaction_count: u32,
}

#[derive(Debug, Serialize)]
#[cfg_attr(feature = "test-support", derive(utoipa::ToSchema))]
pub struct RejectedRow {
    /// Line number in the file.
    row_number: u32,
    reason: RejectReason,
    /// The cells of the row as text.
    cells: Vec<String>,
}

#[cfg_attr(feature = "test-support", utoipa::path(
    post,
    path = "/imports/preview",
    operation_id = "previewStatementFile",
    tag = "importing",
    summary = "Reads the file and returns what is needed to map it. Stores nothing",
    request_body(content = StatementUpload, content_type = "multipart/form-data"),
    responses(
        (status = 200, description = "How the file is read", body = ImportPreview),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse),
        (status = 413, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn preview_statement_file(
    State(application): State<Application>,
    request: Request,
) -> Result<Json<ImportPreview>, ApiError> {
    let mut record = Record::start();
    let result = preview(&application, request, &mut record).await;
    record.write(Event::ImportPreviewed, result.as_ref().err());
    result.map(Json)
}

async fn preview(
    application: &Application,
    request: Request,
    record: &mut Record,
) -> Result<ImportPreview, ApiError> {
    let upload = upload::receive(request, &application.statement_limits).await?;
    let (sent, account) = check(application, &upload, record).await?;
    let kind = StatementKind::of(&upload.file);
    let reader = reader_of(&upload.file, application.statement_limits);
    let clock = application.clock;
    let account_id = upload.account_id.clone();
    let header_row = upload.header_row;
    if sent.is_some() && header_row.is_some() {
        return Err(mapping_invalid());
    }
    let mut preview = contained(move || {
        PreviewStatementFile {
            reader: &reader,
            column_names: &EmbeddedColumnNames,
            clock: &clock,
        }
        .run(&upload.file, sent.as_ref(), header_row, &account)
    })
    .await
    .ok_or_else(reader_panicked)??;
    record.add(Field::Rows(preview.row_count));
    record.add(Field::IgnoredLines(preview.ignored_line_count));
    let rows = std::mem::take(&mut preview.rows);
    let readable_row_count = rows.len();
    let found = application
        .run(move |application, unit| {
            FindElsewhere {
                accounts: unit,
                imports: unit,
                current_owner: &application.current_owner,
            }
            .run(&account_id, &rows)
            .map_err(ApiError::from)
        })
        .await?;
    Ok(ImportPreview::of(kind, preview, readable_row_count, found))
}

#[cfg_attr(feature = "test-support", utoipa::path(
    post,
    path = "/imports",
    operation_id = "importStatementFile",
    tag = "importing",
    summary = "Imports the file with the mapping sent, or with the remembered one when none is sent",
    request_body(content = StatementUpload, content_type = "multipart/form-data"),
    responses(
        (status = 201, description = "The import, and the rows left out", body = ImportResult),
        (status = 401, response = crate::platform::contract::ProblemResponse),
        (status = 404, response = crate::platform::contract::ProblemResponse),
        (status = 409, response = crate::platform::contract::ProblemResponse),
        (status = 413, response = crate::platform::contract::ProblemResponse),
        (status = 422, response = crate::platform::contract::ProblemResponse)
    )
))]
pub async fn import_statement_file(
    State(application): State<Application>,
    request: Request,
) -> Result<(StatusCode, Json<ImportResult>), ApiError> {
    let mut record = Record::start();
    let result = import(&application, request, &mut record).await;
    record.write(Event::ImportStored, result.as_ref().err());
    result.map(|result| (StatusCode::CREATED, Json(result)))
}

async fn import(
    application: &Application,
    request: Request,
    record: &mut Record,
) -> Result<ImportResult, ApiError> {
    let upload = upload::receive(request, &application.statement_limits).await?;
    let (sent, account) = check(application, &upload, record).await?;
    let Upload {
        account_id,
        file,
        file_name,
        money_in_confirmed,
        other_account_confirmed,
        ..
    } = upload;

    // Outside the unit of work, which holds the only connection to the store.
    let reader = reader_of(&file, application.statement_limits);
    let clock = application.clock;
    let statement = contained(move || {
        ReadStatementFile {
            reader: &reader,
            column_names: &EmbeddedColumnNames,
            clock: &clock,
        }
        .run(&file, sent, &account, money_in_confirmed)
    })
    .await
    .ok_or_else(reader_panicked)??;

    let (stored, statement) = application
        .run(move |application, unit| {
            ImportStatementFile {
                accounts: unit,
                imports: unit,
                events: &Subscribers { unit },
                current_owner: &application.current_owner,
                clock: &application.clock,
                ids: &application.ids,
            }
            .run(&account_id, &file_name, &statement, other_account_confirmed)
            .map(|stored| (stored, statement))
            .map_err(ApiError::from)
        })
        .await?;
    record.import(&stored.import);
    Ok(ImportResult {
        import: stored.into(),
        mapping_used: statement.mapping.into(),
        mapping_not_remembered: statement.not_remembered.map(MappingNotRemembered::from),
        rejected_rows: statement
            .rejected
            .into_iter()
            .map(RejectedRow::from)
            .collect(),
    })
}

/// The log line of a preview or an import: identifiers, counts, duration and
/// a cause — nothing of the file (SP-003, Behavior 8).
struct Record {
    started: Instant,
    fields: Vec<Field>,
}

impl Record {
    fn start() -> Self {
        Record {
            started: Instant::now(),
            fields: Vec::new(),
        }
    }

    fn add(&mut self, field: Field) {
        self.fields.push(field);
    }

    fn import(&mut self, import: &importing::Import) {
        self.fields
            .extend(Uuid::parse_str(&import.id).map(Field::Import));
        self.add(Field::Added(import.added_count));
        self.add(Field::Skipped(import.skipped_count));
        self.add(Field::Rejected(import.rejected_count));
    }

    fn write(mut self, done: Event, error: Option<&ApiError>) {
        self.add(Field::DurationMs(
            u64::try_from(self.started.elapsed().as_millis()).unwrap_or(u64::MAX),
        ));
        self.fields
            .extend(error.map(|error| Field::Cause(error.cause())));
        let event = error.map_or(done, |_| Event::ImportRefused);
        logging::log(event, &self.fields);
    }
}

/// The mapping sent, whose form is valid, and what is known of the account,
/// which exists.
async fn check(
    application: &Application,
    upload: &Upload,
    record: &mut Record,
) -> Result<(Option<importing::ColumnMapping>, AccountReading), ApiError> {
    let account_id = upload.account_id.clone();
    let account = application
        .run(move |application, unit| {
            FindAccount {
                accounts: unit,
                current_owner: &application.current_owner,
            }
            .run(&account_id)
            .map_err(ApiError::from)
        })
        .await?
        .ok_or(ApiError::not_found())?;
    // Only now: before, it was text sent by somebody.
    record
        .fields
        .extend(Uuid::parse_str(&upload.account_id).map(Field::Account));
    let sent = upload.mapping.as_deref().map(read_mapping).transpose()?;
    Ok((sent, account))
}

fn mapping_invalid() -> ApiError {
    ApiError::unprocessable(ProblemCode::MappingInvalid, Cause::MappingInvalid)
}

fn read_mapping(text: &[u8]) -> Result<importing::ColumnMapping, ApiError> {
    if text.len() > MAX_MAPPING_BYTES {
        return Err(mapping_invalid());
    }
    let sent: ColumnMapping = serde_json::from_slice(text).map_err(|_| mapping_invalid())?;
    let amount = match (
        sent.amount_mode,
        sent.amount_column,
        sent.debit_column,
        sent.credit_column,
    ) {
        (AmountMode::Signed, Some(amount), None, None) => importing::AmountColumns::Signed(amount),
        (AmountMode::DebitCredit, None, Some(debit), Some(credit)) => {
            importing::AmountColumns::DebitCredit { debit, credit }
        }
        _ => return Err(mapping_invalid()),
    };
    let positive_is_spending = match (sent.amount_mode, sent.positive_is_spending) {
        // The two columns say it.
        (AmountMode::DebitCredit, Some(true)) => return Err(mapping_invalid()),
        (AmountMode::DebitCredit, _) => Some(false),
        (AmountMode::Signed, sign) => sign,
    };
    let mapping = importing::ColumnMapping {
        header_row: sent.header_row,
        date_column: sent.date_column,
        description_column: sent.description_column,
        amount,
        positive_is_spending,
    };
    if !mapping.has_distinct_columns() {
        return Err(mapping_invalid());
    }
    Ok(mapping)
}

/// A parser that panics refuses the file and nothing else.
fn reader_panicked() -> ApiError {
    ApiError::unprocessable(ProblemCode::FileNotReadable, Cause::ReaderPanicked)
}

impl From<StatementRefused> for ApiError {
    fn from(refused: StatementRefused) -> Self {
        match refused {
            StatementRefused::Unreadable(reason) => reason.into(),
            StatementRefused::MappingRequired => {
                ApiError::unprocessable(ProblemCode::MappingRequired, Cause::MappingRequired)
            }
            StatementRefused::LayoutChanged => {
                ApiError::conflict(ProblemCode::LayoutChanged, Cause::LayoutChanged)
            }
            StatementRefused::SignRequired => {
                ApiError::unprocessable(ProblemCode::SignRequired, Cause::SignRequired)
            }
            StatementRefused::MappingInvalid => mapping_invalid(),
            StatementRefused::DebitCreditColumns => {
                ApiError::unprocessable(ProblemCode::DebitCreditColumns, Cause::DebitCreditColumns)
            }
            StatementRefused::NoReadableRows => {
                ApiError::unprocessable(ProblemCode::NoReadableRows, Cause::NoReadableRows)
            }
            StatementRefused::MoneyInUnconfirmed => {
                ApiError::conflict(ProblemCode::MoneyInUnconfirmed, Cause::MoneyInUnconfirmed)
            }
        }
    }
}

impl From<StatementUnreadable> for ApiError {
    fn from(reason: StatementUnreadable) -> Self {
        let not_readable = |cause| ApiError::unprocessable(ProblemCode::FileNotReadable, cause);
        let not_accepted = |cause| ApiError::unprocessable(ProblemCode::FileTypeNotAccepted, cause);
        match reason {
            StatementUnreadable::Empty => not_readable(Cause::FileEmpty),
            StatementUnreadable::LineUnreadable => not_readable(Cause::LineUnreadable),
            StatementUnreadable::TableNotFound => not_readable(Cause::TableNotFound),
            StatementUnreadable::HeaderMissing => {
                ApiError::unprocessable(ProblemCode::HeaderMissing, Cause::HeaderMissing)
            }
            StatementUnreadable::NoDataRow => not_readable(Cause::NoDataRow),
            StatementUnreadable::NotAWorkbook => not_accepted(Cause::FileNotAWorkbook),
            StatementUnreadable::NotText => not_accepted(Cause::FileNotText),
            StatementUnreadable::Markup => not_accepted(Cause::FileIsMarkup),
            StatementUnreadable::WorkbookUnreadable => not_readable(Cause::WorkbookUnreadable),
            StatementUnreadable::NoVisibleSheet => not_readable(Cause::NoVisibleSheet),
            StatementUnreadable::TooSlow => not_readable(Cause::ReadingTooSlow),
            StatementUnreadable::ReaderPanicked => reader_panicked(),
            StatementUnreadable::TooManyEntries => ApiError::file_too_large(Cause::TooManyEntries),
            StatementUnreadable::TooMuchContent => ApiError::file_too_large(Cause::TooMuchContent),
            StatementUnreadable::TooManyCells => ApiError::file_too_large(Cause::TooManyCells),
            StatementUnreadable::TooManyLines => ApiError::file_too_large(Cause::TooManyLines),
            StatementUnreadable::TooManyFields => ApiError::file_too_large(Cause::TooManyFields),
            StatementUnreadable::FieldTooLong => ApiError::file_too_large(Cause::FieldTooLong),
        }
    }
}

impl From<ImportStatementFileError> for ApiError {
    fn from(error: ImportStatementFileError) -> Self {
        match error {
            ImportStatementFileError::AccountUnknown => ApiError::not_found(),
            ImportStatementFileError::FoundElsewhere => {
                ApiError::conflict(ProblemCode::FoundInOtherAccount, Cause::FoundInOtherAccount)
            }
            ImportStatementFileError::Store(failure) => failure.into(),
        }
    }
}

impl From<importing::ColumnMapping> for ColumnMapping {
    fn from(mapping: importing::ColumnMapping) -> Self {
        let (amount_mode, amount_column, debit_column, credit_column) = match mapping.amount {
            importing::AmountColumns::Signed(amount) => {
                (AmountMode::Signed, Some(amount), None, None)
            }
            importing::AmountColumns::DebitCredit { debit, credit } => {
                (AmountMode::DebitCredit, None, Some(debit), Some(credit))
            }
        };
        ColumnMapping {
            header_row: mapping.header_row,
            date_column: mapping.date_column,
            description_column: mapping.description_column,
            amount_mode,
            amount_column,
            debit_column,
            credit_column,
            positive_is_spending: mapping.positive_is_spending,
        }
    }
}

impl From<StatementKind> for FileKind {
    fn from(kind: StatementKind) -> Self {
        match kind {
            StatementKind::Csv => FileKind::Csv,
            StatementKind::Workbook(Workbook::Xlsx) => FileKind::Xlsx,
            StatementKind::Workbook(Workbook::Xls) => FileKind::Xls,
        }
    }
}

impl From<importing::HeaderCandidate> for HeaderCandidate {
    fn from(line: importing::HeaderCandidate) -> Self {
        HeaderCandidate {
            row_number: line.number,
            cells: line.cells,
        }
    }
}

impl ImportPreview {
    fn of(
        kind: StatementKind,
        preview: importing::StatementPreview,
        readable_row_count: usize,
        found: Option<FoundElsewhere>,
    ) -> Self {
        ImportPreview {
            rejected_row_count: preview.rejected_row_count,
            rejected_rows: preview
                .rejected_rows
                .map(|rows| rows.into_iter().map(RejectedRow::from).collect()),
            sheet: preview.sheet.map(|sheet| SheetRead {
                name: sheet.name,
                unread_count: sheet.unread_count,
            }),
            // The reader accepts far fewer lines than this can hold.
            readable_row_count: preview
                .interpreted_rows
                .is_some()
                .then(|| u32::try_from(readable_row_count).unwrap_or(u32::MAX)),
            header_candidates: preview
                .header_candidates
                .into_iter()
                .map(HeaderCandidate::from)
                .collect(),
            file_kind: kind.into(),
            header_row: preview.header_row,
            columns: preview.columns,
            sample_rows: preview.sample_rows,
            ignored_line_count: preview.ignored_line_count,
            layout_changed: preview.layout_changed,
            remembered_mapping: preview.remembered_mapping.map(ColumnMapping::from),
            proposed_mapping: preview.proposed_mapping.map(ColumnMapping::from),
            sign_undecided: preview.sign_undecided,
            mapping_not_remembered: preview.not_remembered.map(MappingNotRemembered::from),
            found_in_other_account: found.map(FoundInOtherAccount::from),
            interpreted_rows: preview
                .interpreted_rows
                .map(|rows| rows.into_iter().map(InterpretedRow::from).collect()),
            mostly_money_in: preview.mostly_money_in,
        }
    }
}

impl From<importing::NotRemembered> for MappingNotRemembered {
    fn from(reason: importing::NotRemembered) -> Self {
        match reason {
            importing::NotRemembered::WithoutName => MappingNotRemembered::WithoutName,
            importing::NotRemembered::NameRepeated => MappingNotRemembered::NameRepeated,
            importing::NotRemembered::NameLikeData => MappingNotRemembered::NameLikeData,
        }
    }
}

impl From<FoundElsewhere> for FoundInOtherAccount {
    fn from(found: FoundElsewhere) -> Self {
        // The reader accepts far fewer lines than this can hold.
        let count = |rows: usize| u32::try_from(rows).unwrap_or(u32::MAX);
        FoundInOtherAccount {
            account_id: found.account_id,
            account_name: found.account_name,
            row_count: count(found.row_count),
            file_row_count: count(found.file_row_count),
            confirmation_required: found.needs_confirmation,
            import_id: found.import_id,
            import_file_name: found.import_file_name,
            imported_at: instant_text(found.imported_at),
            import_row_count: count(found.import_row_count),
            import_count: count(found.import_count),
        }
    }
}

impl From<shared::Direction> for Direction {
    fn from(direction: shared::Direction) -> Self {
        match direction {
            shared::Direction::In => Direction::In,
            shared::Direction::Out => Direction::Out,
        }
    }
}

impl From<Direction> for shared::Direction {
    fn from(direction: Direction) -> Self {
        match direction {
            Direction::In => shared::Direction::In,
            Direction::Out => shared::Direction::Out,
        }
    }
}

impl From<importing::InterpretedRow> for InterpretedRow {
    fn from(row: importing::InterpretedRow) -> Self {
        let empty = InterpretedRow {
            row_number: row.number,
            ..InterpretedRow::default()
        };
        match row.reading {
            Ok(reading) => InterpretedRow {
                movement_date: Some(date_text(reading.movement_date)),
                description: Some(reading.description),
                amount_cents: Some(reading.amount.cents()),
                direction: Some(reading.amount.direction().into()),
                ..empty
            },
            Err(reason) => InterpretedRow {
                reject_reason: Some(reason.into()),
                ..empty
            },
        }
    }
}

impl From<importing::RejectReason> for RejectReason {
    fn from(reason: importing::RejectReason) -> Self {
        match reason {
            importing::RejectReason::DateUnreadable => RejectReason::DateUnreadable,
            importing::RejectReason::AmountUnreadable => RejectReason::AmountUnreadable,
            importing::RejectReason::DescriptionMissing => RejectReason::DescriptionMissing,
            importing::RejectReason::DebitAndCreditBothFilled => {
                RejectReason::DebitAndCreditBothFilled
            }
        }
    }
}

impl From<importing::RejectedRow> for RejectedRow {
    fn from(row: importing::RejectedRow) -> Self {
        RejectedRow {
            row_number: row.number,
            reason: row.reason.into(),
            cells: row.cells,
        }
    }
}

impl From<importing::StoredImport> for Import {
    fn from(stored: importing::StoredImport) -> Self {
        let importing::StoredImport {
            import,
            account_name,
            transaction_count,
        } = stored;
        Import {
            id: import.id,
            account_id: import.account_id,
            account_name,
            file_name: import.file_name,
            imported_at: instant_text(import.imported_at),
            added_count: import.added_count,
            skipped_count: import.skipped_count,
            rejected_count: import.rejected_count,
            transaction_count,
        }
    }
}
