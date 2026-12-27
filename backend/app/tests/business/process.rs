//! Runs the real process on a temporary folder and captures what it writes.
//! For what cannot be seen from inside: exit codes, standard output and
//! standard error, the files left after a stop.
// Most of the tests that use it exist only on systems with Unix signals.
#![cfg_attr(not(unix), allow(dead_code, unused_mut))]

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use bank_classifier::testing::assert_temporary;
use serde_json::{json, Value};
use tempfile::TempDir;

use crate::sp003_import::mapping_shown;

/// A new temporary folder for the owner only, like the one the product makes.
pub fn data_folder() -> TempDir {
    let mut builder = tempfile::Builder::new();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        builder.permissions(std::fs::Permissions::from_mode(0o700));
    }
    builder.tempdir().unwrap()
}

/// Set in the environment of a test that this suite runs as a child process.
const CHILD: &str = "BANK_CLASSIFIER_TEST_CHILD";

/// The executable with only the data folder set; nothing is inherited that
/// could lead to the person's own data folder or to a fixed port.
pub fn command(data_dir: &Path) -> Command {
    isolated(
        Command::new(env!("CARGO_BIN_EXE_bank-classifier")),
        data_dir,
    )
}

/// The executable started by `sh` after `preparation`, such as a limit.
#[cfg(unix)]
pub fn command_after(preparation: &str, data_dir: &Path) -> Command {
    let mut command = isolated(Command::new("sh"), data_dir);
    command
        .args(["-c", &format!("{preparation}; exec \"$PRODUCT\"")])
        .env("PRODUCT", env!("CARGO_BIN_EXE_bank-classifier"));
    command
}

/// For `command_after`: no file may grow over `bytes`. The unit of `ulimit -f`
/// is not the same in every `sh`, 512 or 1024 bytes, so it is measured with a
/// file that is cut at one unit, written 512 bytes at a time: what a system
/// does with a write that is only half inside the limit does not count. Another
/// size would put the limit somewhere else, so the command stops and says it.
#[cfg(unix)]
pub fn file_size_limit(bytes: u64) -> String {
    format!(
        "probe=$(mktemp); \
         (trap '' XFSZ; ulimit -f 1; dd if=/dev/zero of=\"$probe\" bs=512 count=8) 2>/dev/null; \
         unit=$(($(wc -c <\"$probe\"))); rm -f \"$probe\"; \
         case $unit in 512 | 1024) ;; *) echo \"ulimit -f: unit of $unit bytes\" >&2; exit 97 ;; esac; \
         ulimit -f $(({bytes} / unit))"
    )
}

/// The executable that the system ends (`SIGXFSZ`) when it writes in a file
/// after `bytes`: a kill in the middle of a commit, at the same place each
/// time. Under coverage the profile would not fit, so none is written.
///
/// On Linux the thread that writes gets the signal and does nothing more. On
/// macOS the process gets it, through any of its threads: the write fails, and
/// until the process is gone SQLite has some microseconds to undo the commit.
/// So a test looks at what is on the disk, and tries again (`KILLS`) when the
/// moment it is about has already passed.
#[cfg(unix)]
pub fn command_killed_after(bytes: u64, data_dir: &Path) -> Command {
    let limit = file_size_limit(bytes);
    let mut command = command_after(&format!("ulimit -c 0; {limit}"), data_dir);
    command.env("LLVM_PROFILE_FILE", "/dev/null");
    command
}

/// How many times a test tries to have the process killed at its moment.
#[cfg(unix)]
pub const KILLS: usize = 40;

/// The signal that ends it.
#[cfg(unix)]
pub const FILE_TOO_LARGE: i32 = 25;

/// The executable with a terminal as its output, made by the `script` command
/// of the system, which must be installed. Lines end as in a terminal, `\r\n`.
#[cfg(target_os = "linux")]
pub fn command_in_terminal(data_dir: &Path) -> Command {
    let mut command = isolated(Command::new("script"), data_dir);
    command
        .args(["-qec", "exec \"$PRODUCT\"", "/dev/null"])
        .env("SHELL", "/bin/sh")
        .env("PRODUCT", env!("CARGO_BIN_EXE_bank-classifier"));
    command
}

/// `child_command` with a terminal as its output. For what depends on the
/// system the product is opened on, and so that no test opens a browser: the
/// child says which system that is and what opening a page does. The arguments
/// of `script` are not the same on macOS.
#[cfg(unix)]
pub fn child_in_terminal(name: &str, data_dir: &Path) -> Command {
    const RUN: &str = "exec \"$PRODUCT\" \"$CHILD_TEST\" --exact --nocapture";
    let mut command = isolated(Command::new("script"), data_dir);
    if cfg!(target_os = "macos") {
        command.args(["-q", "/dev/null", "sh", "-c", RUN]);
    } else {
        command.args(["-qec", RUN, "/dev/null"]);
    }
    command
        .env("SHELL", "/bin/sh")
        .env("PRODUCT", std::env::current_exe().unwrap())
        .env("CHILD_TEST", name)
        .env(CHILD, "1");
    command
}

/// The test `name` of this suite as a process of its own: the product with
/// routes that exist only there. See `is_child`.
pub fn child_command(name: &str, data_dir: &Path) -> Command {
    let mut command = isolated(Command::new(std::env::current_exe().unwrap()), data_dir);
    command
        .args([name, "--exact", "--nocapture"])
        .env(CHILD, "1");
    command
}

/// Whether this test was started by `child_command`. In the normal run of the
/// suite such a test does nothing.
pub fn is_child() -> bool {
    std::env::var_os(CHILD).is_some()
}

fn isolated(mut command: Command, data_dir: &Path) -> Command {
    assert_temporary(data_dir);
    command
        .env("BANK_CLASSIFIER_DATA_DIR", data_dir)
        .env_remove("BANK_CLASSIFIER_PORT")
        .env_remove("BANK_CLASSIFIER_ADDRESS")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

/// The same command on the default data folder of a home folder of its own,
/// which must be temporary: the real one is never opened.
#[cfg(unix)]
pub fn in_home(mut command: Command, home: &Path) -> Command {
    assert_temporary(home);
    command
        .env("HOME", home)
        .env_remove("XDG_DATA_HOME")
        .env_remove("BANK_CLASSIFIER_DATA_DIR");
    command
}

/// Waits for a process that must end by itself. One that keeps running is
/// stopped and fails the test, instead of holding the suite for ever.
pub fn output_within(mut child: Child, limit: Duration) -> Output {
    let limit = Instant::now() + limit;
    while child.try_wait().unwrap().is_none() {
        if Instant::now() > limit {
            child.kill().unwrap();
            child.wait().unwrap();
            panic!("the process kept running");
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    child.wait_with_output().unwrap()
}

/// What the product logged. The test runner, in a child process, prints its
/// own text around the lines of the product.
pub fn logged(output: &[u8]) -> Vec<Value> {
    String::from_utf8(output.to_vec())
        .unwrap()
        .lines()
        .filter_map(|line| line.find('{').map(|start| &line[start..]))
        .map(|line| serde_json::from_str(line).expect("a JSON line"))
        .collect()
}

pub struct RunningProcess {
    child: Option<Child>,
    data_dir: PathBuf,
    pub port: u16,
}

impl RunningProcess {
    pub fn start(data_dir: &Path) -> Self {
        Self::spawn(command(data_dir), data_dir)
    }

    /// Starts the process and finds its address where everybody does: in the
    /// two session files of its data folder.
    pub fn spawn(mut command: Command, data_dir: &Path) -> Self {
        let mut running = RunningProcess {
            child: Some(command.spawn().unwrap()),
            data_dir: data_dir.to_path_buf(),
            port: 0,
        };
        let limit = Instant::now() + Duration::from_secs(20);
        loop {
            let ended = running.child.as_mut().unwrap().try_wait().unwrap();
            assert!(ended.is_none(), "the process stopped at start-up");
            assert!(Instant::now() < limit, "the process did not start");
            // Files left by an earlier process do not answer with their token.
            if let Some(port) = running.published_port() {
                running.port = port;
                if running.session_status().as_deref() == Some("204") {
                    return running;
                }
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }

    fn published_port(&self) -> Option<u16> {
        let address = std::fs::read_to_string(self.data_dir.join("session.address")).ok()?;
        address.strip_prefix("http://127.0.0.1:")?.parse().ok()
    }

    pub fn token(&self) -> String {
        std::fs::read_to_string(self.data_dir.join("session.token")).unwrap_or_default()
    }

    pub fn id(&self) -> u32 {
        self.child.as_ref().unwrap().id()
    }

    /// The status of `GET /api/session` with the token of the token file.
    pub fn session_status(&self) -> Option<String> {
        let answer = self.try_send(&format!(
            "GET /api/session HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nAuthorization: Bearer {}",
            self.port,
            self.token()
        ))?;
        answer.get(9..12).map(str::to_string)
    }

    /// Reading waits for the answer or for the end of the process, without a
    /// limit: how long a large file takes depends on what else the computer is
    /// doing, and a client that gives up cancels its own import.
    pub fn connect(&self) -> TcpStream {
        self.try_connect().unwrap()
    }

    /// Nothing when the process ended.
    pub fn try_connect(&self) -> Option<TcpStream> {
        TcpStream::connect((Ipv4Addr::LOCALHOST, self.port)).ok()
    }

    /// Sends raw bytes, so a test controls exactly what is on the wire.
    pub fn send(&self, head: &str) -> String {
        self.try_send(head).expect("an answer")
    }

    /// Creates an account as the interface does and returns its id.
    pub fn new_account(&self, name: &str) -> String {
        let input = json!({ "name": name, "type": "checking" });
        let (status, account) = self.send_json("POST", "/api/accounts", &input);
        assert_eq!(status, 201);
        account["id"].as_str().unwrap().to_string()
    }

    /// Sends a form with a statement file as the interface does. Returns the
    /// status and the body of the answer.
    pub fn post_statement(&self, route: &str, parts: &[(&str, &[u8])]) -> (u16, String) {
        self.try_post_statement(route, parts).expect("an answer")
    }

    /// The same; nothing when the process ended before it answered.
    pub fn try_post_statement(
        &self,
        route: &str,
        parts: &[(&str, &[u8])],
    ) -> Option<(u16, String)> {
        const EDGE: &str = "----edge-of-the-form";
        let mut body = Vec::new();
        for (name, content) in parts {
            let file_name = match *name {
                "file" => "; filename=\"segredo-do-nome.csv\"",
                _ => "",
            };
            body.extend(
                format!("--{EDGE}\r\nContent-Disposition: form-data; name=\"{name}\"{file_name}\r\n\r\n")
                    .bytes(),
            );
            body.extend(*content);
            body.extend(b"\r\n");
        }
        body.extend(format!("--{EDGE}--\r\n").bytes());

        let (port, token) = (self.port, self.token());
        let mut stream = self.try_connect()?;
        let head = format!(
            "POST {route} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             Origin: http://127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\
             Content-Type: multipart/form-data; boundary={EDGE}\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n",
            body.len()
        );
        stream.write_all(head.as_bytes()).ok()?;
        stream.write_all(&body).ok()?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer).ok()?;
        let (head, body) = answer.split_once("\r\n\r\n")?;
        Some((head[9..12].parse().unwrap(), body.to_string()))
    }

    /// Sends JSON as the interface does; `Null` is no body. Returns the status
    /// and the answer.
    pub fn send_json(&self, method: &str, route: &str, body: &Value) -> (u16, Value) {
        let body = match body {
            Value::Null => String::new(),
            body => body.to_string(),
        };
        let (port, token) = (self.port, self.token());
        let mut stream = self.connect();
        let request = format!(
            "{method} {route} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\n\
             Origin: http://127.0.0.1:{port}\r\nAuthorization: Bearer {token}\r\n\
             Content-Type: application/json\r\nContent-Length: {}\r\n\
             Connection: close\r\n\r\n{body}",
            body.len()
        );
        stream.write_all(request.as_bytes()).unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        let (head, body) = answer.split_once("\r\n\r\n").unwrap();
        // Without the message of the library, which may quote the answer.
        let body = serde_json::from_str(body).unwrap_or_else(|_| panic!("the answer is no JSON"));
        (head[9..12].parse().unwrap(), body)
    }

    /// Previews a file and imports it with the mapping shown. A failure tells only the
    /// status.
    pub fn import(&self, account: &str, file: &[u8]) -> Value {
        let parts = [("account_id", account.as_bytes()), ("file", file)];
        let (status, preview) = self.post_statement("/api/imports/preview", &parts);
        assert!(status == 200, "the preview is refused: {status}");
        let read = |text: &str| -> Value {
            serde_json::from_str(text).unwrap_or_else(|_| panic!("the answer is no JSON"))
        };
        let mapping = mapping_shown(&read(&preview)).to_string();
        let parts = [parts[0], parts[1], ("mapping", mapping.as_bytes())];
        let (status, result) = self.post_statement("/api/imports", &parts);
        assert!(status == 201, "the import is refused: {status}");
        read(&result)
    }

    fn try_send(&self, head: &str) -> Option<String> {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port)).ok()?;
        stream
            .write_all(format!("{head}\r\nConnection: close\r\n\r\n").as_bytes())
            .ok()?;
        let mut answer = String::new();
        stream.read_to_string(&mut answer).ok()?;
        Some(answer)
    }

    /// Asks the process to stop with `signal` and returns what it wrote.
    #[cfg(unix)]
    pub fn stop(self, signal: &str) -> Output {
        self.signal(signal);
        self.output_within(Duration::from_secs(20))
    }

    /// Ends it at once, without another process in between: `kill` takes longer
    /// to start than some of the work that is to be cut off.
    pub fn kill(&mut self) {
        self.child.as_mut().unwrap().kill().unwrap();
    }

    #[cfg(unix)]
    pub fn signal(&self, signal: &str) {
        let sent = Command::new("kill")
            .args([format!("-{signal}"), self.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
    }

    pub fn output_within(mut self, limit: Duration) -> Output {
        output_within(self.child.take().unwrap(), limit)
    }
}

impl Drop for RunningProcess {
    fn drop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
