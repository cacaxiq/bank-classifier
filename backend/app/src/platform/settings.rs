//! Settings come from the environment only; the defaults run with none set.

use std::net::{IpAddr, Ipv4Addr};
use std::path::PathBuf;
use std::time::Duration;

use super::logging::Cause;

pub const ADDRESS_VARIABLE: &str = "BANK_CLASSIFIER_ADDRESS";
pub const PORT_VARIABLE: &str = "BANK_CLASSIFIER_PORT";
pub const DATA_DIR_VARIABLE: &str = "BANK_CLASSIFIER_DATA_DIR";

/// The only address the product listens on (ADR 0015).
pub const LISTEN_ADDRESS: Ipv4Addr = Ipv4Addr::LOCALHOST;

const DATA_FOLDER_NAME: &str = "bank-classifier";

/// The largest statement file accepted. No environment variable changes them;
/// tests lower them.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatementLimits {
    pub file_bytes: usize,
    pub lines: usize,
    /// In one line.
    pub fields: usize,
    /// In one field.
    pub characters: usize,
    /// In the archive that an `.xlsx` file is.
    pub archive_entries: usize,
    /// Of all that is in that archive, once decompressed.
    pub uncompressed_bytes: usize,
    /// Of the part of that archive with the formats of the cells. The library
    /// needs thirty times as much memory to hold it.
    pub styles_bytes: usize,
    /// In one tag of that part. The library copies the name of a font and the code
    /// of a format into each cell format.
    pub styles_tag_bytes: usize,
    /// The cell formats, which Excel limits to this number.
    pub cell_formats: usize,
    /// In one tag that tells where a part of the archive is. The library copies
    /// it for each sheet.
    pub relation_tag_bytes: usize,
    pub sheets: usize,
    /// In all the sheets of an `.xls` file, the empty ones between others
    /// included.
    pub cells: usize,
    /// To read a spreadsheet.
    pub reading_time: Duration,
}

impl StatementLimits {
    /// What a request may hold besides the file.
    const REQUEST_MARGIN_BYTES: usize = 64 * 1024;

    pub fn request_bytes(&self) -> usize {
        self.file_bytes + Self::REQUEST_MARGIN_BYTES
    }
}

impl Default for StatementLimits {
    fn default() -> Self {
        StatementLimits {
            file_bytes: 10 * 1024 * 1024,
            lines: 50_000,
            fields: 100,
            characters: 2_000,
            archive_entries: 1_000,
            uncompressed_bytes: 100 * 1024 * 1024,
            styles_bytes: 10 * 1024 * 1024,
            styles_tag_bytes: 2_000,
            cell_formats: 65_490,
            relation_tag_bytes: 64 * 1024,
            sheets: 1_000,
            cells: 5_000_000,
            reading_time: Duration::from_secs(20),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// A fixed port, only when the person set one. Without it every start
    /// chooses one at random.
    pub port: Option<u16>,
    pub data_dir: PathBuf,
    /// Nobody chose the data folder: it is the one of the operating system,
    /// which the product keeps for its owner (SP-014, Behavior 7).
    pub is_default_folder: bool,
    pub statement_limits: StatementLimits,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsError {
    /// The address is not the literal `127.0.0.1`.
    ListenAddressNotLoopback,
    /// The port or the data folder cannot be used.
    SettingInvalid,
}

impl SettingsError {
    pub fn cause(self) -> Cause {
        match self {
            SettingsError::ListenAddressNotLoopback => Cause::ListenAddressNotLoopback,
            SettingsError::SettingInvalid => Cause::SettingInvalid,
        }
    }
}

/// The operating system family, as far as the default data folder cares.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Platform {
    Linux,
    MacOs,
    Windows,
}

impl Platform {
    pub fn current() -> Self {
        if cfg!(target_os = "windows") {
            Platform::Windows
        } else if cfg!(target_os = "macos") {
            Platform::MacOs
        } else {
            Platform::Linux
        }
    }
}

impl Settings {
    /// Reads the settings of this process.
    pub fn from_environment() -> Result<Self, SettingsError> {
        // A value that is not valid text becomes one no setting accepts, so it
        // is refused instead of being replaced by the default.
        Self::from_lookup(Platform::current(), |name| {
            std::env::var_os(name).map(|value| value.into_string().unwrap_or_default())
        })
    }

    /// Reads the settings through `lookup`, so tests never change the
    /// environment of the test process.
    pub fn from_lookup(
        platform: Platform,
        lookup: impl Fn(&str) -> Option<String>,
    ) -> Result<Self, SettingsError> {
        if let Some(text) = lookup(ADDRESS_VARIABLE) {
            check_listen_address(&text)?;
        }
        let port = lookup(PORT_VARIABLE)
            .map(|text| parse_port(&text))
            .transpose()?;
        let chosen = lookup(DATA_DIR_VARIABLE);
        let is_default_folder = chosen.is_none();
        let data_dir = match chosen {
            Some(text) if text.trim().is_empty() => return Err(SettingsError::SettingInvalid),
            Some(text) => PathBuf::from(text),
            None => default_data_dir(platform, &lookup).ok_or(SettingsError::SettingInvalid)?,
        };
        if !data_dir.is_absolute() {
            return Err(SettingsError::SettingInvalid);
        }
        Ok(Settings {
            port,
            data_dir,
            is_default_folder,
            statement_limits: StatementLimits::default(),
        })
    }
}

/// Accepts the literal `127.0.0.1` and nothing else, judged after parsing.
/// Other loopback addresses are refused too: the `Host` check answers none of
/// them, and `localhost` may lead a browser from `::1` to another program.
fn check_listen_address(text: &str) -> Result<(), SettingsError> {
    match text.parse::<IpAddr>() {
        Ok(IpAddr::V4(address)) if address == LISTEN_ADDRESS => Ok(()),
        _ => Err(SettingsError::ListenAddressNotLoopback),
    }
}

fn parse_port(text: &str) -> Result<u16, SettingsError> {
    match text.parse::<u16>() {
        // Leaving the setting out is the way to let the system choose.
        Ok(port) if port != 0 => Ok(port),
        _ => Err(SettingsError::SettingInvalid),
    }
}

/// The per-user data folder of the operating system.
pub fn default_data_dir(
    platform: Platform,
    lookup: impl Fn(&str) -> Option<String>,
) -> Option<PathBuf> {
    let set = |name: &str| lookup(name).filter(|value| !value.trim().is_empty());
    let base = match platform {
        Platform::Linux => match set("XDG_DATA_HOME") {
            Some(folder) => PathBuf::from(folder),
            None => PathBuf::from(set("HOME")?).join(".local").join("share"),
        },
        Platform::MacOs => PathBuf::from(set("HOME")?)
            .join("Library")
            .join("Application Support"),
        Platform::Windows => PathBuf::from(set("LOCALAPPDATA")?),
    };
    Some(base.join(DATA_FOLDER_NAME))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Complete paths of the system the tests run on: a setting has to be one,
    /// and `/home/someone` is not on Windows.
    const HOME: &str = if cfg!(windows) {
        "C:\\Users\\someone"
    } else {
        "/home/someone"
    };
    const CHOSEN: &str = if cfg!(windows) {
        "C:\\Temp\\somewhere"
    } else {
        "/tmp/somewhere"
    };

    fn environment(
        pairs: &'static [(&'static str, &'static str)],
    ) -> impl Fn(&str) -> Option<String> {
        move |name| {
            pairs
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        }
    }

    #[test]
    fn only_the_literal_loopback_address_is_accepted() {
        assert_eq!(check_listen_address("127.0.0.1"), Ok(()));
        for text in [
            "127.0.0.2",
            "::1",
            "0.0.0.0",
            "::",
            "localhost",
            "example.org",
            "192.168.1.10",
            "10.0.0.1",
            "",
            " 127.0.0.1",
            "127.0.0.1:8765",
            "[::1]",
            "::ffff:127.0.0.1",
        ] {
            assert_eq!(
                check_listen_address(text),
                Err(SettingsError::ListenAddressNotLoopback),
                "{text:?} must be refused"
            );
        }
    }

    #[test]
    fn defaults_run_with_nothing_set_but_the_home_folder() {
        let settings =
            Settings::from_lookup(Platform::Linux, environment(&[("HOME", HOME)])).unwrap();
        assert_eq!(settings.port, None, "chosen at the start");
        assert_eq!(settings.statement_limits.file_bytes, 10_485_760);
        assert_eq!(settings.statement_limits.request_bytes(), 10_551_296);
        assert_eq!(settings.statement_limits.lines, 50_000);
        assert_eq!(settings.statement_limits.fields, 100);
        assert_eq!(settings.statement_limits.characters, 2_000);
        assert_eq!(settings.statement_limits.archive_entries, 1_000);
        assert_eq!(settings.statement_limits.uncompressed_bytes, 104_857_600);
        assert_eq!(settings.statement_limits.styles_bytes, 10_485_760);
        assert_eq!(settings.statement_limits.styles_tag_bytes, 2_000);
        assert_eq!(settings.statement_limits.cell_formats, 65_490);
        assert_eq!(settings.statement_limits.relation_tag_bytes, 65_536);
        assert_eq!(settings.statement_limits.sheets, 1_000);
        assert_eq!(settings.statement_limits.cells, 5_000_000);
        assert_eq!(settings.statement_limits.reading_time.as_secs(), 20);
        assert_eq!(
            settings.data_dir,
            PathBuf::from(HOME).join(".local/share/bank-classifier")
        );
    }

    #[test]
    fn default_data_folder_follows_the_operating_system() {
        let linux = environment(&[("HOME", "/home/a"), ("XDG_DATA_HOME", "/data/a")]);
        assert_eq!(
            default_data_dir(Platform::Linux, linux),
            Some(PathBuf::from("/data/a/bank-classifier"))
        );
        let mac = environment(&[("HOME", "/Users/a")]);
        assert_eq!(
            default_data_dir(Platform::MacOs, mac),
            Some(PathBuf::from(
                "/Users/a/Library/Application Support/bank-classifier"
            ))
        );
        let windows = environment(&[("LOCALAPPDATA", "C:\\Users\\a\\AppData\\Local")]);
        assert_eq!(
            default_data_dir(Platform::Windows, windows),
            Some(PathBuf::from("C:\\Users\\a\\AppData\\Local").join("bank-classifier"))
        );
        assert_eq!(default_data_dir(Platform::Linux, environment(&[])), None);
        assert_eq!(
            default_data_dir(Platform::Linux, environment(&[("HOME", " ")])),
            None
        );
    }

    #[test]
    fn settings_are_read_from_the_three_variables() {
        let settings = Settings::from_lookup(
            Platform::Linux,
            environment(&[
                ("BANK_CLASSIFIER_ADDRESS", "127.0.0.1"),
                ("BANK_CLASSIFIER_PORT", "18765"),
                ("BANK_CLASSIFIER_DATA_DIR", CHOSEN),
            ]),
        )
        .unwrap();
        assert_eq!(settings.port, Some(18765));
        assert_eq!(settings.data_dir, PathBuf::from(CHOSEN));
    }

    #[test]
    fn invalid_values_stop_the_start() {
        let cases: [&'static [(&'static str, &'static str)]; 7] = [
            &[("HOME", HOME), ("BANK_CLASSIFIER_PORT", "0")],
            &[("HOME", HOME), ("BANK_CLASSIFIER_PORT", "70000")],
            &[("HOME", HOME), ("BANK_CLASSIFIER_PORT", "http")],
            &[("HOME", HOME), ("BANK_CLASSIFIER_PORT", "")],
            &[("HOME", HOME), ("BANK_CLASSIFIER_DATA_DIR", "")],
            &[
                ("HOME", HOME),
                ("BANK_CLASSIFIER_DATA_DIR", "relative/folder"),
            ],
            &[],
        ];
        for pairs in cases {
            assert_eq!(
                Settings::from_lookup(Platform::Linux, environment(pairs)),
                Err(SettingsError::SettingInvalid),
                "{pairs:?}"
            );
        }
        assert_eq!(
            Settings::from_lookup(
                Platform::Linux,
                environment(&[("HOME", HOME), ("BANK_CLASSIFIER_ADDRESS", "0.0.0.0")])
            ),
            Err(SettingsError::ListenAddressNotLoopback)
        );
    }

    #[test]
    fn errors_map_to_log_causes() {
        assert_eq!(
            SettingsError::ListenAddressNotLoopback.cause(),
            Cause::ListenAddressNotLoopback
        );
        assert_eq!(SettingsError::SettingInvalid.cause(), Cause::SettingInvalid);
    }
}
