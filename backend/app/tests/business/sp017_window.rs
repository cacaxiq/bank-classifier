//! SP-017/TC-2 to TC-6: the product opened from a window, which is a terminal
//! as its output, and with its output captured, which stays as it was.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::io::{self, Write};
use std::os::unix::fs::PermissionsExt;
use std::os::unix::process::ExitStatusExt;
use std::path::Path;
use std::process::{Command, ExitCode, Output, Stdio};
use std::time::{Duration, Instant};

use bank_classifier::platform::settings::Platform;
use bank_classifier::testing::run_process_on;
use serde_json::Value;

use crate::process::{
    child_command, child_in_terminal, command, command_after, data_folder, is_child, logged,
    output_within, RunningProcess,
};
use crate::sp016_private::file;

const LIMIT: Duration = Duration::from_secs(20);
const SESSION_FILES: [&str; 4] = [
    "session.address",
    "session.token",
    "session.html",
    "session.version",
];
const LOG: &str = "bank-classifier.log";
/// No build of this suite sets the version.
const VERSION: &str = "desenvolvimento";
/// Where the child writes the commands that would open a page.
const OPENED: &str = "OPENED_PAGES";
const ENTER: &str = "Prima Enter para fechar esta janela.";

/// Not a test by itself: the process of a window, on the system the test says.
#[test]
fn window_child() {
    fn note(command: Command) -> io::Result<()> {
        let page = command.get_args().next().unwrap();
        assert!(fs::read_to_string(page)?.contains("http://127.0.0.1:"));
        let mut words = vec![command.get_program()];
        words.extend(command.get_args());
        let words: Vec<_> = words.iter().map(|word| word.to_str().unwrap()).collect();
        let mut file = fs::OpenOptions::new()
            .append(true)
            .create(true)
            .open(std::env::var_os(OPENED).unwrap())?;
        writeln!(file, "{}", words.join("|"))
    }
    if !is_child() {
        return;
    }
    let platform = match std::env::var("CHILD_PLATFORM").unwrap().as_str() {
        "macos" => Platform::MacOs,
        "windows" => Platform::Windows,
        _ => Platform::Linux,
    };
    let code = run_process_on(platform, note);
    if format!("{code:?}") != format!("{:?}", ExitCode::SUCCESS) {
        std::process::exit(2);
    }
}

/// The product in a window of `platform`. The pages it opens go to a file
/// beside the data folder.
struct Desktop {
    parent: tempfile::TempDir,
    platform: &'static str,
}

impl Desktop {
    fn new(platform: &'static str) -> Self {
        let parent = data_folder();
        fs::create_dir(parent.path().join("data")).unwrap();
        fs::set_permissions(parent.path().join("data"), Permissions::from_mode(0o700)).unwrap();
        Desktop { parent, platform }
    }

    fn folder(&self) -> std::path::PathBuf {
        self.parent.path().join("data")
    }

    fn set(&self, mut command: Command) -> Command {
        command
            .env("CHILD_PLATFORM", self.platform)
            .env("SystemRoot", "/windows")
            .env(OPENED, self.parent.path().join("opened"));
        command
    }

    fn window(&self) -> Command {
        self.set(child_in_terminal(
            "sp017_window::window_child",
            &self.folder(),
        ))
    }

    fn captured(&self) -> Command {
        self.set(child_command("sp017_window::window_child", &self.folder()))
    }

    fn opened(&self) -> Vec<String> {
        let opened = fs::read_to_string(self.parent.path().join("opened")).unwrap_or_default();
        opened.lines().map(str::to_string).collect()
    }

    fn page_command(&self) -> String {
        let program = match self.platform {
            "macos" => "/usr/bin/open",
            _ => "/windows/explorer.exe",
        };
        format!(
            "{program}|{}",
            self.folder().join("session.html").to_str().unwrap()
        )
    }

    fn read(&self, name: &str) -> String {
        fs::read_to_string(self.folder().join(name)).unwrap()
    }

    /// Every file of the data folder with its content.
    fn files(&self) -> Vec<(String, Vec<u8>)> {
        let mut files: Vec<_> = fs::read_dir(self.folder())
            .unwrap()
            .map(|entry| entry.unwrap())
            .map(|entry| {
                let name = entry.file_name().into_string().unwrap();
                (name, fs::read(entry.path()).unwrap())
            })
            .collect();
        files.sort();
        files
    }
}

/// What the product wrote, with plain line ends and without what the test
/// runner prints around it, nor what `script` of macOS shows when its own
/// input ends: `^D` and two steps back.
fn shown(output: &Output) -> String {
    let text = String::from_utf8(output.stdout.clone())
        .unwrap()
        .replace("^D\u{8}\u{8}", "")
        .replace("\r\n", "\n");
    match text.split_once("running 1 test\n") {
        Some((_, text)) => text
            .split("test sp017_window::")
            .next()
            .unwrap()
            .to_string(),
        None => text,
    }
}

fn refused(mut command: Command) -> String {
    let output = output_within(command.spawn().unwrap(), LIMIT);
    assert_eq!(output.status.code(), Some(2));
    shown(&output)
}

/// The process inside the terminal: `script` is the one this suite started.
fn inside(terminal: &RunningProcess) -> String {
    let found = Command::new("pgrep")
        .args(["-P", &terminal.id().to_string()])
        .output()
        .unwrap();
    let text = String::from_utf8(found.stdout).unwrap();
    assert_eq!(text.lines().count(), 1, "{text}");
    text.trim().to_string()
}

fn signal(process: &str, name: &str) {
    let sent = Command::new("kill")
        .args([&format!("-{name}"), process])
        .status()
        .unwrap();
    assert!(sent.success());
}

fn no_session_file(folder: &Path) -> bool {
    SESSION_FILES.iter().all(|name| !folder.join(name).exists())
}

// SP-017/TC-1 (the command), Behaviors 2 and 3
#[test]
fn sp017_tc1_a_window_opens_the_page_and_says_what_the_window_is() {
    for platform in ["macos", "windows"] {
        let desktop = Desktop::new(platform);
        let running = RunningProcess::spawn(desktop.window(), &desktop.folder());
        let (port, token) = (running.port, running.token());
        assert_eq!(desktop.opened(), [desktop.page_command()]);
        for name in SESSION_FILES {
            let file = desktop.folder().join(name);
            let mode = fs::metadata(file).unwrap().permissions().mode() & 0o777;
            assert_eq!(mode, 0o600, "{name}");
        }
        assert_eq!(desktop.read("session.version"), VERSION);
        let address = format!("http://127.0.0.1:{port}/#token={token}");
        assert!(desktop.read("session.html").contains(&address));

        signal(&inside(&running), "INT");
        let output = running.output_within(LIMIT);
        assert!(output.status.success());
        assert_eq!(
            shown(&output),
            format!(
                "Classificador Bancário, versão {VERSION}\n\
                 A aplicação abriu no seu navegador. Deixe esta janela aberta enquanto a usa.\n\
                 Para terminar, feche esta janela. Os seus dados ficam guardados.\n\
                 Se a página não abriu, copie este endereço para o navegador:\n{address}\n"
            )
        );
        assert!(no_session_file(&desktop.folder()));
    }
}

// SP-017, Behavior 2: on Linux, and when others could have written the page.
#[test]
fn sp017_a_window_that_opens_nothing_says_to_use_the_address() {
    for (platform, mode) in [("linux", 0o700), ("macos", 0o702), ("windows", 0o740)] {
        let desktop = Desktop::new(platform);
        fs::set_permissions(desktop.folder(), Permissions::from_mode(mode)).unwrap();
        let running = RunningProcess::spawn(desktop.window(), &desktop.folder());
        let (port, token) = (running.port, running.token());

        let again = refused(desktop.window());
        assert!(again.starts_with("O Classificador Bancário já está a correr."));
        assert_eq!(again.contains(&token), mode == 0o700);
        assert_eq!(again.contains(ENTER), platform == "windows");

        signal(&inside(&running), "INT");
        assert_eq!(
            shown(&running.output_within(LIMIT)),
            format!(
                "Classificador Bancário, versão {VERSION}\n\
                 Abra este endereço no navegador e deixe esta janela aberta enquanto usa a \
                 aplicação:\nhttp://127.0.0.1:{port}/#token={token}\n\
                 Para terminar, feche esta janela. Os seus dados ficam guardados.\n"
            )
        );
        assert_eq!(desktop.opened(), [""; 0]);
    }
}

// SP-017/TC-2
#[test]
fn sp017_tc2_opened_again_it_shows_the_page_of_the_running_one() {
    for platform in ["macos", "windows"] {
        let desktop = Desktop::new(platform);
        let running = RunningProcess::spawn(desktop.window(), &desktop.folder());
        let before = desktop.files();
        assert!(before.iter().any(|(name, _)| name == LOG));
        assert_eq!(
            refused(desktop.window()),
            "O Classificador Bancário já está aberto. Abrimos a página no seu navegador.\n"
        );
        assert_eq!(
            desktop.opened(),
            [desktop.page_command(), desktop.page_command()]
        );
        assert!(desktop.files() == before, "a file of the first changed");
        assert_eq!(running.session_status().as_deref(), Some("204"));
    }
}

// Review of cycle 07, 4: closed with a request in progress, and opened again
// at once. The first is still there, for up to 5 seconds, and answers nobody.
#[test]
fn sp017_opened_again_while_the_first_is_stopping_it_starts_normally() {
    let desktop = Desktop::new("macos");
    let folder = desktop.folder();
    let first = RunningProcess::spawn(desktop.window(), &folder);
    let mut half = first.connect();
    half.write_all(b"GET /api/hea").unwrap();
    assert_eq!(first.session_status().as_deref(), Some("204"));
    let (port, token) = (first.port, first.token());
    signal(&inside(&first), "HUP");
    let until = Instant::now() + LIMIT;
    while !no_session_file(&folder) {
        assert!(Instant::now() < until, "the address is still there");
        std::thread::sleep(Duration::from_millis(5));
    }
    // It has no address any more, and has not ended: it still answers this.
    half.write_all(format!("lth HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n").as_bytes())
        .unwrap();
    let second = std::thread::scope(|scope| {
        let second = scope.spawn(|| RunningProcess::spawn(desktop.window(), &folder));
        half.write_all(b"\r\n").unwrap();
        let mut answer = String::new();
        std::io::Read::read_to_string(&mut half, &mut answer).unwrap();
        assert!(answer.starts_with("HTTP/1.1 200 "), "{answer}");
        second.join().unwrap()
    });
    assert!(first.output_within(LIMIT).status.success());
    assert_ne!(second.token(), token);
    let address = format!("http://127.0.0.1:{}/#token={}", second.port, second.token());
    signal(&inside(&second), "INT");
    let text = shown(&second.output_within(LIMIT));
    assert!(
        text.contains("A aplicação abriu no seu navegador."),
        "{text}"
    );
    assert!(text.contains(&address) && !text.contains(&token));
    assert_eq!(desktop.opened().len(), 2);
}

/// Holds the folder as an instance does that is stopping: without an address.
fn held(folder: &Path) -> fs::File {
    let lock = fs::File::create(folder.join("instance.lock")).unwrap();
    lock.lock().unwrap();
    lock
}

/// Starts the window with its output in a file, and waits for `text` there.
fn started_until(desktop: &Desktop, text: &str) -> (std::process::Child, std::path::PathBuf) {
    let screen = desktop.parent.path().join("screen");
    let mut window = desktop.window();
    window.stdout(fs::File::create(&screen).unwrap());
    let child = window.spawn().unwrap();
    let until = Instant::now() + LIMIT;
    while !fs::read_to_string(&screen).unwrap().contains(text) {
        assert!(Instant::now() < until, "{text:?} was not shown");
        std::thread::sleep(Duration::from_millis(5));
    }
    (child, screen)
}

#[test]
fn sp017_the_window_says_that_it_waits_and_then_starts() {
    let desktop = Desktop::new("windows");
    let lock = held(&desktop.folder());
    let (mut child, screen) = started_until(&desktop, "Aguarde um momento…");
    assert!(no_session_file(&desktop.folder()));
    drop(lock);
    let until = Instant::now() + LIMIT;
    let text = || fs::read_to_string(&screen).unwrap();
    while !text().contains("A aplicação abriu no seu navegador.") {
        assert!(Instant::now() < until, "{}", text());
        std::thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(desktop.opened(), [desktop.page_command()]);
    child.kill().unwrap();
    child.wait().unwrap();
}

#[test]
fn sp017_an_instance_that_does_not_finish_is_said_in_plain_words() {
    for platform in ["macos", "windows"] {
        let desktop = Desktop::new(platform);
        let _lock = held(&desktop.folder());
        let before = desktop.files();
        let text = refused(desktop.window());
        let enter = match platform {
            "windows" => format!("{ENTER}\n"),
            _ => String::new(),
        };
        assert_eq!(
            text.trim_end(),
            format!(
                "Aguarde um momento…\n\
                 O Classificador Bancário ainda não acabou de abrir ou de fechar noutra \
                 janela. Os seus dados não foram alterados. Espere um minuto e abra este \
                 programa outra vez. Se voltar a acontecer, reinicie o computador.\n{enter}"
            )
            .trim_end()
        );
        assert!(desktop.files() == before);
        assert_eq!(desktop.opened(), [""; 0]);
    }
}

// SP-017/TC-2
#[test]
fn sp017_tc2_another_version_that_is_running_is_not_opened() {
    for (platform, waits) in [("macos", false), ("windows", true)] {
        let desktop = Desktop::new(platform);
        let _running = RunningProcess::spawn(desktop.window(), &desktop.folder());
        let version = desktop.folder().join("session.version");
        for other in [Some("2026-12-28-7be7f93"), None] {
            match other {
                Some(other) => fs::write(&version, other).unwrap(),
                None => fs::remove_file(&version).unwrap(),
            }
            let before = desktop.files();
            let enter = if waits {
                format!("{ENTER}\n")
            } else {
                String::new()
            };
            let text = refused(desktop.window());
            assert_eq!(
                text.trim_end(),
                format!(
                    "Está aberta outra versão do Classificador Bancário. Feche a janela dela \
                     e abra este programa outra vez.\n{enter}"
                )
                .trim_end()
            );
            assert!(desktop.files() == before);
        }
        assert_eq!(desktop.opened(), [desktop.page_command()], "the first one");
    }
}

// SP-017/TC-3
#[test]
fn sp017_tc3_a_refusal_shows_its_code_and_waits_for_enter_on_windows() {
    for platform in ["macos", "windows"] {
        let desktop = Desktop::new(platform);
        let refuse = |mut command: Command| {
            command.env("BANK_CLASSIFIER_PORT", "http");
            command
        };
        let screen = desktop.parent.path().join("screen");
        let mut window = refuse(desktop.window());
        window
            .stdin(Stdio::piped())
            .stdout(fs::File::create(&screen).unwrap());
        let mut child = window.spawn().unwrap();
        let until = Instant::now() + LIMIT;
        let text = || fs::read_to_string(&screen).unwrap();
        let last = match platform {
            "windows" => ENTER,
            _ => "Código: setting_invalid",
        };
        while !text().contains(last) {
            assert!(Instant::now() < until, "{}", text());
            std::thread::sleep(Duration::from_millis(20));
        }
        assert!(text().contains("Uma definição não é válida."));
        assert!(text().contains("Código: setting_invalid"));
        assert!(!text().contains('{'), "a line of the log: {}", text());
        if platform == "windows" {
            std::thread::sleep(Duration::from_millis(500));
            assert!(child.try_wait().unwrap().is_none(), "it did not wait");
            child.stdin.as_mut().unwrap().write_all(b"\n").unwrap();
        }
        let output = output_within(child, LIMIT);
        assert_eq!(output.status.code(), Some(2));
        assert_eq!(text().contains(ENTER), platform == "windows");

        // Captured: the line of the log alone, and no waiting (TC-5).
        let captured = refused(refuse(desktop.captured()));
        assert_eq!(
            captured,
            "{\"cause\":\"setting_invalid\",\"event\":\"start_refused\"}\n"
        );
    }
}

// SP-017/TC-4
#[test]
fn sp017_tc4_closing_the_window_stops_the_program_and_keeps_what_was_saved() {
    // The signal alone, and the terminal gone with everything it does.
    for terminal_goes in [false, true] {
        let desktop = Desktop::new("macos");
        let folder = desktop.folder();
        let running = RunningProcess::spawn(desktop.window(), &folder);
        let account = running.new_account("Conta");
        running.import(&account, &file("GUARDADO", 20));
        let product = inside(&running);
        let closed = Instant::now();
        if terminal_goes {
            running.signal("KILL");
        } else {
            signal(&product, "HUP");
        }
        let is_stopped = || {
            let log = desktop.read(LOG);
            log.lines().last() == Some("{\"event\":\"app_stopped\"}")
        };
        while !is_stopped() {
            assert!(closed.elapsed() < Duration::from_secs(5), "still running");
            std::thread::sleep(Duration::from_millis(20));
        }
        let output = running.output_within(LIMIT);
        assert_eq!(output.status.success(), !terminal_goes);
        assert!(no_session_file(&folder));

        let next = RunningProcess::start(&folder);
        let (_, page) = next.send_json("GET", "/api/transactions", &Value::Null);
        assert_eq!(page["total_count"], 20);
    }
}

// SP-017, Behavior 6: the system may say twice that the window is gone; what
// is in progress still gets its time. A second Ctrl+C ends the wait, as before.
#[test]
fn sp017_a_window_closed_twice_does_not_cut_off_a_request() {
    let desktop = Desktop::new("macos");
    let running = RunningProcess::spawn(desktop.window(), &desktop.folder());
    let mut half = running.connect();
    half.write_all(b"GET /api/hea").unwrap();
    assert_eq!(running.session_status().as_deref(), Some("204"));
    let product = inside(&running);
    let asked = Instant::now();
    signal(&product, "HUP");
    std::thread::sleep(Duration::from_millis(300));
    signal(&product, "HUP");
    assert!(running.output_within(LIMIT).status.success());
    let took = asked.elapsed();
    assert!(took > Duration::from_secs(4) && took < Duration::from_secs(7));
    let last = desktop.read(LOG).lines().last().unwrap().to_string();
    assert!(last.contains("stop_deadline_reached"), "{last}");
}

// SP-017/TC-5
#[test]
fn sp017_tc5_captured_output_is_as_before() {
    let desktop = Desktop::new("macos");
    let folder = desktop.folder();
    for name in ["captured", "nohup"] {
        let running = match name {
            "captured" => RunningProcess::spawn(desktop.captured(), &folder),
            _ => RunningProcess::spawn(command_after("trap '' HUP", &folder), &folder),
        };
        if name == "nohup" {
            // `nohup` starts the program with this signal ignored.
            running.signal("HUP");
            std::thread::sleep(Duration::from_millis(500));
            assert_eq!(running.session_status().as_deref(), Some("204"));
        }
        let port = running.port;
        let output = running.stop("TERM");
        assert!(output.status.success());
        let lines = logged(&output.stdout);
        assert_eq!(lines[0]["event"], "app_started");
        assert_eq!(lines[0]["port"], port);
        assert_eq!(lines.last().unwrap()["event"], "app_stopped");
        assert!(!shown(&output).contains("Classificador"));
        assert!(!folder.join(LOG).exists());
    }
    assert_eq!(desktop.opened(), [""; 0]);

    // Without `nohup` the signal ends it, as any program that says nothing.
    let running = RunningProcess::start(&folder);
    running.signal("HUP");
    assert_eq!(running.output_within(LIMIT).status.signal(), Some(1));
}

/// The lines of a log without what changes from run to run.
fn plain(log: &[u8]) -> Vec<Value> {
    let mut lines = logged(log);
    for line in &mut lines {
        for name in ["port", "duration_ms"] {
            if let Some(value) = line.get_mut(name) {
                assert!(value.is_u64());
                *value = Value::Null;
            }
        }
    }
    lines
}

// SP-017, Behavior 7; the requests are those of SP-001/TC-6.
#[test]
fn sp017_the_log_of_a_window_has_the_same_lines_and_no_personal_data() {
    let desktop = Desktop::new("macos");
    let folder = desktop.folder();
    fs::write(folder.join(LOG), "of an earlier start").unwrap();
    fs::set_permissions(folder.join(LOG), Permissions::from_mode(0o644)).unwrap();
    let ask = |running: &RunningProcess| {
        let host = format!("Host: 127.0.0.1:{}", running.port);
        for request in [
            "GET /raw-path-a HTTP/1.1\r\nHost: foreign-host.example".to_string(),
            format!("POST /api/raw-path-b HTTP/1.1\r\n{host}"),
            format!("GET /raw-path-d?raw-query=2 HTTP/1.1\r\n{host}"),
            "raw-garbage".to_string(),
        ] {
            running.send(&request);
        }
        let account = running.new_account(&format!("Segredo {}", running.port));
        running.import(&account, &file("MARCADOR", 3));
        running.token()
    };
    let running = RunningProcess::spawn(desktop.window(), &folder);
    let token = ask(&running);
    signal(&inside(&running), "INT");
    let output = running.output_within(LIMIT);
    let log = fs::read(folder.join(LOG)).unwrap();
    let mode = fs::metadata(folder.join(LOG)).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    // The one of the start before is kept, for the owner only too.
    let earlier = folder.join("bank-classifier.earlier.log");
    assert_eq!(fs::read(&earlier).unwrap(), b"of an earlier start");
    let mode = fs::metadata(&earlier).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600);
    assert!(!shown(&output).contains('{'), "a line in the window");

    let text = String::from_utf8(log.clone()).unwrap();
    for secret in [
        token.as_str(),
        folder.to_str().unwrap(),
        "raw-",
        "foreign",
        "Segredo",
        "segredo",
        "MARCADOR",
        "COMPRA",
    ] {
        assert!(!text.contains(secret), "{secret:?} is in the log");
    }
    let captured = data_folder();
    let running = RunningProcess::start(captured.path());
    ask(&running);
    let events = |log: &[u8]| -> Vec<Value> {
        let mut lines = plain(log);
        for line in &mut lines {
            let line = line.as_object_mut().unwrap();
            line.retain(|name, _| !name.ends_with("_id"));
        }
        lines
    };
    assert_eq!(events(&log), events(&running.stop("INT").stdout));
}

// SP-017, Behavior 7: a place where no file can be made does not stop her.
#[test]
fn sp017_a_log_that_cannot_be_made_does_not_stop_the_start() {
    let desktop = Desktop::new("macos");
    fs::create_dir(desktop.folder().join(LOG)).unwrap();
    let running = RunningProcess::spawn(desktop.window(), &desktop.folder());
    signal(&inside(&running), "INT");
    let output = running.output_within(LIMIT);
    assert!(output.status.success());
    assert!(!shown(&output).contains('{'));
}

// SP-017/TC-6
#[test]
fn sp017_tc6_every_start_has_a_port_nobody_can_guess() {
    let folder = data_folder();
    let ports: Vec<u16> = (0..20)
        .map(|_| {
            let mut command = command(folder.path());
            command.stdout(Stdio::null());
            RunningProcess::spawn(command, folder.path()).port
        })
        .collect();
    assert!(ports.iter().all(|port| *port >= 49_152), "{ports:?}");
    let next = ports
        .windows(2)
        .filter(|pair| pair[0].abs_diff(pair[1]) <= 2);
    assert!(next.count() <= 1, "{ports:?}");
}
