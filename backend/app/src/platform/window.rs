//! The product opened from a window by a person who does not use a terminal
//! (SP-017, Behaviors 2 to 5): the page that opens by itself and what the
//! window says.
//!
//! What depends on the system is here and in `stop`, and goes by a value where
//! it can, so that a test on one system sees the others.

use std::ffi::OsStr;
use std::io::{self, IsTerminal, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::session::{self, PAGE_FILE_NAME};
use super::settings::Platform;
use super::{files, refusal_text};

/// The version of this program, from whoever built it.
pub const VERSION: &str = version(option_env!("BANK_CLASSIFIER_BUILD"));

const fn version(build: Option<&'static str>) -> &'static str {
    match build {
        Some(build) if !build.is_empty() => build,
        _ => "desenvolvimento",
    }
}

/// How the system of the window does what is not the same everywhere.
#[derive(Clone, Copy)]
pub struct Window {
    pub platform: Platform,
    /// Runs the command that opens a page. Tests give another.
    pub run: fn(Command) -> io::Result<()>,
}

impl Window {
    pub fn of_this_system() -> Self {
        Window {
            platform: Platform::current(),
            run: start_and_forget,
        }
    }

    /// Opens the page of the instance running on this folder in the browser.
    /// `false` when it was not opened: the person needs the address then.
    pub fn open_page(&self, data_dir: &Path) -> bool {
        // Others could have written the page, or read the token in it.
        if !matches!(files::open_to_others(data_dir), Ok(false)) {
            return false;
        }
        let system_root = std::env::var_os("SystemRoot");
        let page = data_dir.join(PAGE_FILE_NAME);
        command_to_open(self.platform, system_root.as_deref(), &page)
            .is_some_and(|command| (self.run)(command).is_ok())
    }

    /// Keeps the window until the person has read it. Only Windows closes it
    /// with the program.
    pub fn wait_for_enter(&self) {
        if self.platform == Platform::Windows && io::stdin().is_terminal() {
            show("Prima Enter para fechar esta janela.\n");
            let _ = io::stdin().read_line(&mut String::new());
        }
    }
}

/// The command of the system that opens a file in the browser, by its full
/// path and without a shell. Its only argument is the file: the arguments of a
/// process can be read by other accounts, so never the address with the token.
fn command_to_open(
    platform: Platform,
    system_root: Option<&OsStr>,
    page: &Path,
) -> Option<Command> {
    let program = match platform {
        Platform::Linux => return None,
        Platform::MacOs => PathBuf::from("/usr/bin/open"),
        Platform::Windows => {
            let system_root = system_root.filter(|folder| !folder.is_empty())?;
            Path::new(system_root).join("explorer.exe")
        }
    };
    let mut command = Command::new(program);
    command.arg(page);
    Some(command)
}

/// Does not wait for the command, nor judge how it ended: Explorer says that it
/// failed when it did not. The window shows the address in any case.
fn start_and_forget(mut command: Command) -> io::Result<()> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// Straight to the window, never through the log: the text may hold the token.
/// The caller knows that there is one.
pub fn show(text: &str) {
    let _ = io::stdout().lock().write_all(text.as_bytes());
}

/// What the window says while the product runs. `opened` is whether the page
/// was opened in the browser.
pub fn started_text(opened: bool, address: &str) -> String {
    const HOW_TO_STOP: &str = "Para terminar, feche esta janela. Os seus dados ficam guardados.";
    let title = format!("Classificador Bancário, versão {VERSION}");
    if opened {
        format!(
            "{title}\n\
             A aplicação abriu no seu navegador. Deixe esta janela aberta enquanto a usa.\n\
             {HOW_TO_STOP}\n\
             Se a página não abriu, copie este endereço para o navegador:\n{address}\n"
        )
    } else {
        format!(
            "{title}\n\
             Abra este endereço no navegador e deixe esta janela aberta enquanto usa a \
             aplicação:\n{address}\n{HOW_TO_STOP}\n"
        )
    }
}

/// The product was opened while it is running on the same folder: shows its
/// page again. Changes nothing.
pub fn opened_again(data_dir: &Path, window: &Window) {
    if session::running_address(data_dir).is_none() {
        show(refusal_text::NOT_FINISHED);
    } else if session::running_version(data_dir).as_deref() != Some(VERSION) {
        show(refusal_text::ANOTHER_VERSION);
    } else if window.open_page(data_dir) {
        return show(refusal_text::ALREADY_OPEN);
    } else {
        show(&refusal_text::already_running(Some(data_dir)));
    }
    window.wait_for_enter();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_version_is_the_one_of_the_build() {
        assert_eq!(version(Some("2026-12-28-7be7f93")), "2026-12-28-7be7f93");
        assert_eq!(version(Some("")), "desenvolvimento");
        assert_eq!(version(None), "desenvolvimento");
    }

    // SP-017/TC-1
    #[test]
    fn sp017_tc1_the_command_has_the_path_of_the_page_and_nothing_else() {
        let page = Path::new("/dados/da pessoa/session.html");
        let of = |platform, system_root: Option<&str>| {
            command_to_open(platform, system_root.map(OsStr::new), page).map(|command| {
                let arguments: Vec<_> = command.get_args().map(OsStr::to_os_string).collect();
                assert_eq!(arguments, [page.as_os_str()]);
                PathBuf::from(command.get_program())
            })
        };
        assert_eq!(
            of(Platform::MacOs, None),
            Some(PathBuf::from("/usr/bin/open"))
        );
        assert_eq!(
            of(Platform::Windows, Some("C:\\Windows")),
            Some(Path::new("C:\\Windows").join("explorer.exe"))
        );
        assert_eq!(of(Platform::Windows, Some("")), None);
        assert_eq!(of(Platform::Windows, None), None);
        assert_eq!(of(Platform::Linux, Some("C:\\Windows")), None);
    }

    #[test]
    fn a_page_the_system_does_not_open_is_not_said_to_be_open() {
        let folder = tempfile::tempdir().unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let owner_only = std::fs::Permissions::from_mode(0o700);
            std::fs::set_permissions(folder.path(), owner_only).unwrap();
        }
        let window = |run| Window {
            platform: Platform::MacOs,
            run,
        };
        assert!(window(|_| Ok(())).open_page(folder.path()));
        let fails = |_| Err(io::ErrorKind::NotFound.into());
        assert!(!window(fails).open_page(folder.path()));
        let missing = folder.path().join("no-such-program");
        assert!(start_and_forget(Command::new(missing)).is_err());
        assert!(!window(|_| Ok(())).open_page(&folder.path().join("missing")));
    }

    #[test]
    fn the_command_runs_without_the_window() {
        // This test program, asked for a test that does not exist.
        let mut command = Command::new(std::env::current_exe().unwrap());
        command.arg("no-such-test-of-the-product");
        assert!(start_and_forget(command).is_ok());
    }

    #[test]
    fn the_window_says_what_to_do_whether_the_page_opened_or_not() {
        let address = "http://127.0.0.1:50000/#token=abc";
        let opened = started_text(true, address);
        let lines: Vec<_> = opened.lines().collect();
        assert_eq!(
            lines,
            [
                format!("Classificador Bancário, versão {VERSION}").as_str(),
                "A aplicação abriu no seu navegador. Deixe esta janela aberta enquanto a usa.",
                "Para terminar, feche esta janela. Os seus dados ficam guardados.",
                "Se a página não abriu, copie este endereço para o navegador:",
                address,
            ]
        );
        let not_opened = started_text(false, address);
        let lines: Vec<_> = not_opened.lines().skip(1).collect();
        assert_eq!(
            lines,
            [
                "Abra este endereço no navegador e deixe esta janela aberta enquanto usa a \
                 aplicação:",
                address,
                "Para terminar, feche esta janela. Os seus dados ficam guardados.",
            ]
        );
    }
}
