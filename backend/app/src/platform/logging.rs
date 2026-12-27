//! The one logging function.
//!
//! It writes one JSON line to standard output, or to a file when the program
//! runs in a window (SP-017, Behavior 7), and has no parameter that
//! accepts free text: the event is a fixed name, every field is a number or a
//! value of a closed enumeration, and the cause is a code. A library's error
//! message, a path, a query string or the start-up token cannot be passed in,
//! because there is no type to carry them (architecture section 5, F3).

use std::fs::{self, File};
use std::io::{self, Write};
use std::panic::Location;
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Instant;

use axum::extract::MatchedPath;
use bank_classifier_core::ports::StoreFailure;
use serde_json::{Map, Value};
use uuid::Uuid;

use super::files::{make_owner_only, replace_by_owner_only_file};

/// What happened. A fixed name per variant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    AppStarted,
    AppStopped,
    StartRefused,
    Request,
    ImportPreviewed,
    ImportStored,
    ImportRefused,
    CategoryCorrected,
    CategoryCreated,
    CategoryChanged,
    CategoryDeleted,
    RuleCreated,
    RuleChanged,
    RuleDeleted,
    ImportDeleted,
    AccountDeleted,
    AllDataDeleted,
    Panic,
    /// Something is wrong that does not stop the process; the cause says what.
    Warning,
}

impl Event {
    pub fn name(self) -> &'static str {
        match self {
            Event::AppStarted => "app_started",
            Event::AppStopped => "app_stopped",
            Event::StartRefused => "start_refused",
            Event::Request => "request",
            Event::ImportPreviewed => "import_previewed",
            Event::ImportStored => "import_stored",
            Event::ImportRefused => "import_refused",
            Event::CategoryCorrected => "category_corrected",
            Event::CategoryCreated => "category_created",
            Event::CategoryChanged => "category_changed",
            Event::CategoryDeleted => "category_deleted",
            Event::RuleCreated => "rule_created",
            Event::RuleChanged => "rule_changed",
            Event::RuleDeleted => "rule_deleted",
            Event::ImportDeleted => "import_deleted",
            Event::AccountDeleted => "account_deleted",
            Event::AllDataDeleted => "all_data_deleted",
            Event::Panic => "panic",
            Event::Warning => "warning",
        }
    }
}

/// Why something failed. The closed set of codes a log line may carry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Cause {
    ListenAddressNotLoopback,
    SettingInvalid,
    DataFolderUnavailable,
    TokenFileUnavailable,
    PortUnavailable,
    ServerFailed,
    HostNotAllowed,
    OriginNotAllowed,
    SessionRequired,
    BodyTooLarge,
    ContentTypeNotJson,
    NotFound,
    AlreadyRunning,
    DataFolderReadableByOthers,
    StopDeadlineReached,
    HandlerPanicked,
    BodyUnreadable,
    MigrationFailed,
    MigrationCopyFailed,
    StoreNewerThanProgram,
    StoreDamaged,
    JournalUncertain,
    JournalNotNeeded,
    StoreReadableByOthers,
    StoreUnavailable,
    StoreConstraintFailed,
    StoreFailed,
    StartingDataInvalid,
    NameTaken,
    ValidationFailed,
    FileTooLarge,
    ContentTypeNotMultipart,
    PartMissing,
    PartRepeated,
    TooManyParts,
    LayoutChanged,
    MappingRequired,
    MappingInvalid,
    DebitCreditColumns,
    FileEmpty,
    FileNotAWorkbook,
    FileNotText,
    FileIsMarkup,
    TooManyLines,
    TooManyFields,
    FieldTooLong,
    LineUnreadable,
    TooManyEntries,
    TooMuchContent,
    TooManyCells,
    WorkbookUnreadable,
    NoVisibleSheet,
    ReadingTooSlow,
    TableNotFound,
    HeaderMissing,
    NoDataRow,
    ReaderPanicked,
    NoReadableRows,
    MoneyInUnconfirmed,
    SignRequired,
    FoundInOtherAccount,
    RuleTextTooShort,
    CategoryUnknown,
    CategoryProtected,
}

impl Cause {
    pub fn code(self) -> &'static str {
        match self {
            Cause::ListenAddressNotLoopback => "listen_address_not_loopback",
            Cause::SettingInvalid => "setting_invalid",
            Cause::DataFolderUnavailable => "data_folder_unavailable",
            Cause::TokenFileUnavailable => "token_file_unavailable",
            Cause::PortUnavailable => "port_unavailable",
            Cause::ServerFailed => "server_failed",
            Cause::HostNotAllowed => "host_not_allowed",
            Cause::OriginNotAllowed => "origin_not_allowed",
            Cause::SessionRequired => "session_required",
            Cause::BodyTooLarge => "body_too_large",
            Cause::ContentTypeNotJson => "content_type_not_json",
            Cause::NotFound => "not_found",
            Cause::AlreadyRunning => "already_running",
            Cause::DataFolderReadableByOthers => "data_folder_readable_by_others",
            Cause::StopDeadlineReached => "stop_deadline_reached",
            Cause::HandlerPanicked => "handler_panicked",
            Cause::BodyUnreadable => "body_unreadable",
            Cause::MigrationFailed => "migration_failed",
            Cause::MigrationCopyFailed => "migration_copy_failed",
            Cause::StoreNewerThanProgram => "store_newer_than_program",
            Cause::StoreDamaged => "store_damaged",
            Cause::JournalUncertain => "journal_uncertain",
            Cause::JournalNotNeeded => "journal_not_needed",
            Cause::StoreReadableByOthers => "store_readable_by_others",
            Cause::StoreUnavailable => "store_unavailable",
            Cause::StoreConstraintFailed => "store_constraint_failed",
            Cause::StoreFailed => "store_failed",
            Cause::StartingDataInvalid => "starting_data_invalid",
            Cause::NameTaken => "name_taken",
            Cause::ValidationFailed => "validation_failed",
            Cause::FileTooLarge => "file_too_large",
            Cause::ContentTypeNotMultipart => "content_type_not_multipart",
            Cause::PartMissing => "part_missing",
            Cause::PartRepeated => "part_repeated",
            Cause::TooManyParts => "too_many_parts",
            Cause::LayoutChanged => "layout_changed",
            Cause::MappingRequired => "mapping_required",
            Cause::MappingInvalid => "mapping_invalid",
            Cause::DebitCreditColumns => "debit_credit_columns",
            Cause::FileEmpty => "file_empty",
            Cause::FileNotAWorkbook => "file_not_a_workbook",
            Cause::FileNotText => "file_not_text",
            Cause::FileIsMarkup => "file_is_markup",
            Cause::TooManyLines => "too_many_lines",
            Cause::TooManyFields => "too_many_fields",
            Cause::FieldTooLong => "field_too_long",
            Cause::LineUnreadable => "line_unreadable",
            Cause::TooManyEntries => "too_many_entries",
            Cause::TooMuchContent => "too_much_content",
            Cause::TooManyCells => "too_many_cells",
            Cause::WorkbookUnreadable => "workbook_unreadable",
            Cause::NoVisibleSheet => "no_visible_sheet",
            Cause::ReadingTooSlow => "reading_too_slow",
            Cause::TableNotFound => "table_not_found",
            Cause::HeaderMissing => "header_missing",
            Cause::NoDataRow => "no_data_row",
            Cause::ReaderPanicked => "reader_panicked",
            Cause::NoReadableRows => "no_readable_rows",
            Cause::MoneyInUnconfirmed => "money_in_unconfirmed",
            Cause::SignRequired => "sign_required",
            Cause::FoundInOtherAccount => "found_in_other_account",
            Cause::RuleTextTooShort => "rule_text_too_short",
            Cause::CategoryUnknown => "category_unknown",
            Cause::CategoryProtected => "category_protected",
        }
    }
}

impl From<StoreFailure> for Cause {
    fn from(failure: StoreFailure) -> Self {
        match failure {
            StoreFailure::Unavailable => Cause::StoreUnavailable,
            StoreFailure::ConstraintFailed => Cause::StoreConstraintFailed,
            StoreFailure::Failed => Cause::StoreFailed,
        }
    }
}

/// The request method, reduced to a closed set.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Method {
    Get,
    Head,
    Post,
    Put,
    Patch,
    Delete,
    Options,
    Other,
}

impl Method {
    pub fn of(method: &axum::http::Method) -> Self {
        match method.as_str() {
            "GET" => Method::Get,
            "HEAD" => Method::Head,
            "POST" => Method::Post,
            "PUT" => Method::Put,
            "PATCH" => Method::Patch,
            "DELETE" => Method::Delete,
            "OPTIONS" => Method::Options,
            _ => Method::Other,
        }
    }

    fn name(self) -> &'static str {
        match self {
            Method::Get => "GET",
            Method::Head => "HEAD",
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Patch => "PATCH",
            Method::Delete => "DELETE",
            Method::Options => "OPTIONS",
            Method::Other => "OTHER",
        }
    }
}

/// Which route answered: the template the router matched — text written in
/// this code base, never the raw path or the query of the request.
#[derive(Debug, Clone)]
pub enum Route {
    Template(MatchedPath),
    Interface,
    Unmatched,
}

impl Route {
    fn label(&self) -> &str {
        match self {
            Route::Template(template) => template.as_str(),
            Route::Interface => "interface",
            Route::Unmatched => "unmatched",
        }
    }
}

/// Where a panic happened: source file and line, nothing else. It can only be
/// built from the location the panic machinery reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SourceLocation {
    file: String,
    line: u32,
}

impl SourceLocation {
    pub fn of(location: &Location<'_>) -> Self {
        SourceLocation {
            file: without_personal_prefix(location.file()).to_string(),
            line: location.line(),
        }
    }
}

/// The source path of a dependency starts with the cargo folder inside the
/// home folder of whoever built the executable; keep only `crate/src/...`.
fn without_personal_prefix(file: &str) -> &str {
    const REGISTRY: &str = "/registry/src/";
    match file.find(REGISTRY) {
        Some(start) => {
            let after_registry = &file[start + REGISTRY.len()..];
            match after_registry.find('/') {
                Some(index) => &after_registry[index + 1..],
                None => after_registry,
            }
        }
        None => file,
    }
}

/// The fields a log line may carry.
#[derive(Debug, Clone)]
pub enum Field {
    Port(u16),
    Status(u16),
    DurationMs(u64),
    Method(Method),
    Route(Route),
    Cause(Cause),
    Migration(u32),
    /// What the store answered behind the cause.
    Failure(StoreFailure),
    /// Identifiers are generated by the product and hold nothing else.
    Account(Uuid),
    Import(Uuid),
    Transaction(Uuid),
    Category(Uuid),
    Rule(Uuid),
    /// Rows of the table of a statement file.
    Rows(usize),
    IgnoredLines(u32),
    Added(u32),
    Skipped(u32),
    Rejected(u32),
    /// Transactions removed with their import, their account or everything.
    Removed(u32),
    /// Transactions moved from a deleted category to another.
    Moved(u32),
    /// Rules that went with them.
    MovedRules(u32),
    /// Rules deleted with their category.
    DeletedRules(usize),
    /// Transactions whose category a rule changed.
    Changed(u32),
    /// Transactions that older rules keep from a rule.
    HeldBack(u32),
    Source(SourceLocation),
}

/// Builds the JSON line, without the line break.
pub fn render(event: Event, fields: &[Field]) -> String {
    let mut line = Map::new();
    line.insert("event".into(), Value::from(event.name()));
    for field in fields {
        match field {
            Field::Port(port) => line.insert("port".into(), Value::from(*port)),
            Field::Status(status) => line.insert("status".into(), Value::from(*status)),
            Field::DurationMs(duration) => {
                line.insert("duration_ms".into(), Value::from(*duration))
            }
            Field::Method(method) => line.insert("method".into(), Value::from(method.name())),
            Field::Route(route) => line.insert("route".into(), Value::from(route.label())),
            Field::Cause(cause) => line.insert("cause".into(), Value::from(cause.code())),
            Field::Migration(version) => line.insert("migration".into(), Value::from(*version)),
            Field::Failure(failure) => {
                line.insert("failure".into(), Value::from(Cause::from(*failure).code()))
            }
            Field::Account(id) => line.insert("account_id".into(), Value::from(id.to_string())),
            Field::Import(id) => line.insert("import_id".into(), Value::from(id.to_string())),
            Field::Transaction(id) => {
                line.insert("transaction_id".into(), Value::from(id.to_string()))
            }
            Field::Category(id) => line.insert("category_id".into(), Value::from(id.to_string())),
            Field::Rule(id) => line.insert("rule_id".into(), Value::from(id.to_string())),
            Field::Rows(count) => line.insert("row_count".into(), Value::from(*count)),
            Field::IgnoredLines(count) => {
                line.insert("ignored_line_count".into(), Value::from(*count))
            }
            Field::Added(count) => line.insert("added_count".into(), Value::from(*count)),
            Field::Skipped(count) => line.insert("skipped_count".into(), Value::from(*count)),
            Field::Rejected(count) => line.insert("rejected_count".into(), Value::from(*count)),
            Field::Removed(count) => line.insert("removed_count".into(), Value::from(*count)),
            Field::Moved(count) => line.insert("moved_count".into(), Value::from(*count)),
            Field::MovedRules(count) => line.insert("moved_rule_count".into(), Value::from(*count)),
            Field::DeletedRules(count) => {
                line.insert("deleted_rule_count".into(), Value::from(*count))
            }
            Field::Changed(count) => line.insert("changed_count".into(), Value::from(*count)),
            Field::HeldBack(count) => line.insert("held_back_count".into(), Value::from(*count)),
            Field::Source(source) => {
                line.insert("file".into(), Value::from(source.file.as_str()));
                line.insert("line".into(), Value::from(source.line))
            }
        };
    }
    Value::Object(line).to_string()
}

/// How large each of the two files of the log may be. Whoever finds the port
/// can make the program write a line for each request it refuses (C18).
pub const LOG_FILE_LIMIT: u64 = 5 * 1024 * 1024;

/// The log of a program that runs in a window: the newest lines in one file and
/// the ones before them in another, which are lost first.
#[derive(Debug)]
pub struct LogFile {
    path: PathBuf,
    /// Nothing when it could not be made again.
    file: Option<File>,
    size: u64,
    limit: u64,
    /// Why the start before this one was refused. It is written again in each
    /// new file, so that a flood of lines does not take it away.
    refusal: Option<String>,
}

impl LogFile {
    /// A new log. The one of the start before is kept as the earlier file.
    pub fn replace(path: &Path, limit: u64) -> io::Result<Self> {
        let mut refusal = None;
        let fits = |file: fs::Metadata| file.is_file() && file.len() <= limit;
        if fs::metadata(path).is_ok_and(fits) {
            refusal = refusal_at_the_end(path);
            // Without it there is only the new one.
            let _ = make_owner_only(path).and_then(|()| fs::rename(path, earlier_log(path)));
        }
        Ok(LogFile {
            path: path.to_path_buf(),
            file: Some(replace_by_owner_only_file(path)?),
            size: 0,
            limit,
            refusal,
        })
    }

    fn write(&mut self, line: &str) {
        if self.size + line.len() as u64 > self.limit {
            self.start_another_file();
        }
        self.append(line);
    }

    fn start_another_file(&mut self) {
        // Closed first: Windows may not rename a file that is open.
        self.file = None;
        // When it stays where it is, the next line removes it.
        let _ = fs::rename(&self.path, earlier_log(&self.path));
        self.file = replace_by_owner_only_file(&self.path).ok();
        self.size = 0;
        if let Some(refusal) = self.refusal.clone() {
            self.append(&refusal);
        }
    }

    /// A full disk must not take the process down, and there is nowhere else
    /// to report it.
    fn append(&mut self, line: &str) {
        if let Some(file) = &mut self.file {
            let _ = file.write_all(line.as_bytes());
        }
        self.size += line.len() as u64;
    }
}

/// Beside the log, `bank-classifier.earlier.log`.
fn earlier_log(path: &Path) -> PathBuf {
    path.with_extension("earlier.log")
}

/// The last line of a log, when it says why the start was refused: nothing
/// comes after it.
fn refusal_at_the_end(path: &Path) -> Option<String> {
    let text = fs::read_to_string(path).ok()?;
    let line = text.lines().last()?;
    let fields: Value = serde_json::from_str(line).ok()?;
    (fields["event"] == Event::StartRefused.name()).then(|| format!("{line}\n"))
}

/// Where the lines of this process go.
#[derive(Debug)]
pub enum Destination {
    StandardOutput,
    /// The product runs in a window, which shows no line, and does not own the
    /// data folder yet: the file there may be of another instance.
    Nowhere,
    File(LogFile),
}

static DESTINATION: Mutex<Destination> = Mutex::new(Destination::StandardOutput);

pub fn write_to(destination: Destination) {
    *DESTINATION.lock().unwrap_or_else(PoisonError::into_inner) = destination;
}

/// Writes one JSON line where the lines of this process go.
pub fn log(event: Event, fields: &[Field]) {
    let mut line = render(event, fields);
    line.push('\n');
    let mut destination = DESTINATION.lock().unwrap_or_else(PoisonError::into_inner);
    // A closed standard output must not take the process down,
    // and there is nowhere else to report it.
    let _ = match &mut *destination {
        Destination::StandardOutput => std::io::stdout().lock().write_all(line.as_bytes()),
        Destination::Nowhere => Ok(()),
        Destination::File(file) => {
            file.write(&line);
            Ok(())
        }
    };
}

/// The log line of a change that is kept: identifiers, counts and duration,
/// never a description, the text of a rule or a name.
pub fn record<const COUNT: usize>(event: Event, started: Instant, fields: [Option<Field>; COUNT]) {
    let duration = u64::try_from(started.elapsed().as_millis()).unwrap_or(u64::MAX);
    let fields: Vec<_> = fields
        .into_iter()
        .flatten()
        .chain([Field::DurationMs(duration)])
        .collect();
    log(event, &fields);
}

/// The field of an identifier; nothing for a text that is none.
pub fn identifier(id: &str, field: fn(Uuid) -> Field) -> Option<Field> {
    Uuid::parse_str(id).ok().map(field)
}

/// Replaces the default panic hook, which would print the panic message —
/// text that may hold content of a statement file — to standard error.
pub fn install_panic_hook() {
    std::panic::set_hook(Box::new(|panic| match panic.location() {
        Some(location) => log(Event::Panic, &[Field::Source(SourceLocation::of(location))]),
        None => log(Event::Panic, &[]),
    }));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn lines(file: &Path) -> Vec<String> {
        let text = fs::read_to_string(file).unwrap_or_default();
        text.lines().map(str::to_string).collect()
    }

    // C18 (security, cycle 07)
    #[test]
    fn the_log_stays_under_its_limit_and_keeps_the_newest_lines() {
        const LIMIT: u64 = 1_000;
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("the.log");
        let mut log = LogFile::replace(&file, LIMIT).unwrap();
        let line = |number: usize| format!("{{\"line\":{number:04}}}\n");
        for number in 0..500 {
            log.write(&line(number));
            let sizes = fs::read_dir(folder.path())
                .unwrap()
                .map(|entry| entry.unwrap().metadata().unwrap().len());
            let sizes: Vec<_> = sizes.collect();
            assert!(sizes.len() <= 2 && sizes.iter().all(|size| *size <= LIMIT));
            assert_eq!(lines(&file).last().unwrap(), line(number).trim());
        }
        // The two files follow each other, without a line missing in between.
        let mut kept = lines(&earlier_log(&file));
        kept.extend(lines(&file));
        assert!(kept.len() as u64 * 14 > LIMIT, "{}", kept.len());
        let newest: Vec<_> = (500 - kept.len()..500)
            .map(|number| line(number).trim().to_string())
            .collect();
        assert_eq!(kept, newest);
    }

    // C18: why the last start was refused is still there after the next one,
    // however much that one writes.
    #[test]
    fn the_reason_of_a_refused_start_is_not_lost() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("the.log");
        let refusal = render(
            Event::StartRefused,
            &[Field::Cause(Cause::MigrationFailed), Field::Migration(2)],
        );
        let mut log = LogFile::replace(&file, 1_000).unwrap();
        for _ in 0..200 {
            log.write("{\"event\":\"request\"}\n");
        }
        log.write(&format!("{refusal}\n"));
        assert_eq!(lines(&file).last(), Some(&refusal));

        // The start before has ended, and its file is closed: some systems
        // keep the name of a file that is still open.
        drop(log);
        let mut log = LogFile::replace(&file, 1_000).unwrap();
        assert!(lines(&file).is_empty(), "each start has its own log");
        assert_eq!(lines(&earlier_log(&file)).last(), Some(&refusal));
        for _ in 0..500 {
            log.write("{\"event\":\"request\"}\n");
            let mut all = lines(&earlier_log(&file));
            all.extend(lines(&file));
            assert!(all.contains(&refusal));
        }
        assert!(fs::metadata(&file).unwrap().len() <= 1_000);

        // The one after a start that was not refused has nothing to keep.
        drop(log);
        let mut log = LogFile::replace(&file, 1_000).unwrap();
        for _ in 0..200 {
            log.write("{\"event\":\"request\"}\n");
        }
        assert!(!lines(&file).contains(&refusal));
        assert!(!lines(&earlier_log(&file)).contains(&refusal));
    }

    #[test]
    fn an_earlier_log_that_is_too_large_or_in_the_way_does_not_break_the_limit() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("the.log");
        fs::write(&file, "x".repeat(5_000)).unwrap();
        let mut log = LogFile::replace(&file, 1_000).unwrap();
        assert!(!earlier_log(&file).exists());
        // Nothing can take the place of a folder with something in it.
        fs::create_dir_all(earlier_log(&file).join("inside")).unwrap();
        for _ in 0..500 {
            log.write("{\"event\":\"request\"}\n");
            assert!(fs::metadata(&file).unwrap().len() <= 1_000);
        }
        assert!(!lines(&file).is_empty());
    }

    #[test]
    fn a_line_is_one_json_object() {
        let line = render(Event::AppStarted, &[Field::Port(8765)]);
        assert_eq!(line, r#"{"event":"app_started","port":8765}"#);
        assert!(!line.contains('\n'));
    }

    #[test]
    fn a_request_line_carries_method_route_status_duration_and_cause() {
        let line = render(
            Event::Request,
            &[
                Field::Method(Method::Post),
                Field::Route(Route::Unmatched),
                Field::Status(403),
                Field::DurationMs(2),
                Field::Cause(Cause::OriginNotAllowed),
            ],
        );
        let value: Value = serde_json::from_str(&line).unwrap();
        assert_eq!(value["event"], "request");
        assert_eq!(value["method"], "POST");
        assert_eq!(value["route"], "unmatched");
        assert_eq!(value["status"], 403);
        assert_eq!(value["duration_ms"], 2);
        assert_eq!(value["cause"], "origin_not_allowed");
    }

    #[test]
    fn every_event_and_cause_is_a_lower_snake_case_code() {
        let is_code = |text: &str| {
            !text.is_empty()
                && text
                    .bytes()
                    .all(|byte| byte.is_ascii_lowercase() || byte == b'_')
        };
        for event in [
            Event::AppStarted,
            Event::AppStopped,
            Event::StartRefused,
            Event::Request,
            Event::ImportPreviewed,
            Event::ImportStored,
            Event::ImportRefused,
            Event::CategoryCorrected,
            Event::CategoryCreated,
            Event::CategoryChanged,
            Event::CategoryDeleted,
            Event::RuleCreated,
            Event::RuleChanged,
            Event::RuleDeleted,
            Event::ImportDeleted,
            Event::Panic,
            Event::Warning,
        ] {
            assert!(is_code(event.name()), "{event:?}");
        }
        for cause in [
            Cause::ListenAddressNotLoopback,
            Cause::SettingInvalid,
            Cause::DataFolderUnavailable,
            Cause::TokenFileUnavailable,
            Cause::PortUnavailable,
            Cause::ServerFailed,
            Cause::HostNotAllowed,
            Cause::OriginNotAllowed,
            Cause::SessionRequired,
            Cause::BodyTooLarge,
            Cause::ContentTypeNotJson,
            Cause::NotFound,
            Cause::AlreadyRunning,
            Cause::DataFolderReadableByOthers,
            Cause::StopDeadlineReached,
            Cause::HandlerPanicked,
            Cause::BodyUnreadable,
            Cause::MigrationFailed,
            Cause::MigrationCopyFailed,
            Cause::StoreNewerThanProgram,
            Cause::StoreReadableByOthers,
            Cause::StoreUnavailable,
            Cause::StoreConstraintFailed,
            Cause::StoreFailed,
            Cause::StartingDataInvalid,
            Cause::NameTaken,
            Cause::ValidationFailed,
            Cause::FileTooLarge,
            Cause::ContentTypeNotMultipart,
            Cause::PartMissing,
            Cause::PartRepeated,
            Cause::TooManyParts,
            Cause::LayoutChanged,
            Cause::MappingRequired,
            Cause::MappingInvalid,
            Cause::DebitCreditColumns,
            Cause::FileEmpty,
            Cause::FileNotAWorkbook,
            Cause::FileIsMarkup,
            Cause::TooManyEntries,
            Cause::TooMuchContent,
            Cause::TooManyCells,
            Cause::WorkbookUnreadable,
            Cause::NoVisibleSheet,
            Cause::ReadingTooSlow,
            Cause::FileNotText,
            Cause::TooManyLines,
            Cause::TooManyFields,
            Cause::FieldTooLong,
            Cause::LineUnreadable,
            Cause::TableNotFound,
            Cause::HeaderMissing,
            Cause::NoDataRow,
            Cause::ReaderPanicked,
            Cause::NoReadableRows,
            Cause::MoneyInUnconfirmed,
            Cause::SignRequired,
            Cause::FoundInOtherAccount,
            Cause::RuleTextTooShort,
            Cause::CategoryUnknown,
            Cause::CategoryProtected,
        ] {
            assert!(is_code(cause.code()), "{cause:?}");
        }
    }

    #[test]
    fn an_unusual_method_is_logged_as_other_not_as_its_text() {
        let unusual = axum::http::Method::from_bytes(b"SECRETVERB").unwrap();
        assert_eq!(Method::of(&unusual), Method::Other);
        let line = render(Event::Request, &[Field::Method(Method::of(&unusual))]);
        assert!(!line.contains("SECRETVERB"));
        for (text, expected) in [
            ("GET", Method::Get),
            ("HEAD", Method::Head),
            ("POST", Method::Post),
            ("PUT", Method::Put),
            ("PATCH", Method::Patch),
            ("DELETE", Method::Delete),
            ("OPTIONS", Method::Options),
        ] {
            let method = axum::http::Method::from_bytes(text.as_bytes()).unwrap();
            assert_eq!(Method::of(&method), expected);
            assert!(render(Event::Request, &[Field::Method(expected)]).contains(text));
        }
    }

    #[test]
    fn the_interface_route_has_a_fixed_label() {
        let line = render(Event::Request, &[Field::Route(Route::Interface)]);
        assert_eq!(line, r#"{"event":"request","route":"interface"}"#);
    }

    #[test]
    fn a_panic_line_has_file_and_line_only() {
        let here = Location::caller();
        let line = render(Event::Panic, &[Field::Source(SourceLocation::of(here))]);
        let value: Value = serde_json::from_str(&line).unwrap();
        let object = value.as_object().unwrap();
        assert_eq!(object.len(), 3);
        assert_eq!(value["event"], "panic");
        assert!(value["file"].as_str().unwrap().ends_with("logging.rs"));
        assert_eq!(value["line"], here.line());
    }

    #[test]
    fn the_home_folder_is_cut_from_a_dependency_path() {
        assert_eq!(
            without_personal_prefix(
                "/home/someone/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/calamine-0.41.0/src/xlsx.rs"
            ),
            "calamine-0.41.0/src/xlsx.rs"
        );
        assert_eq!(
            without_personal_prefix("app/src/platform/http.rs"),
            "app/src/platform/http.rs"
        );
        assert_eq!(without_personal_prefix("/x/registry/src/odd"), "odd");
    }
}
