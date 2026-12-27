//! Runs the real executable on a temporary folder and captures what it
//! writes. For what cannot be seen from inside: exit codes, standard output
//! and standard error, the token file after a stop.

use std::io::{Read, Write};
use std::net::{Ipv4Addr, TcpStream};
use std::path::Path;
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

use bank_classifier::testing::assert_temporary;

/// The executable with only the settings given; nothing is inherited that
/// could lead to the person's own data folder.
pub fn command(data_dir: &Path, port: u16) -> Command {
    assert_temporary(data_dir);
    let mut command = Command::new(env!("CARGO_BIN_EXE_bank-classifier"));
    command
        .env("BANK_CLASSIFIER_DATA_DIR", data_dir)
        .env("BANK_CLASSIFIER_PORT", port.to_string())
        .env_remove("BANK_CLASSIFIER_ADDRESS")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    command
}

pub struct RunningProcess {
    child: Option<Child>,
    port: u16,
}

impl RunningProcess {
    pub fn start(data_dir: &Path, port: u16) -> Self {
        let child = command(data_dir, port).spawn().unwrap();
        let mut running = RunningProcess {
            child: Some(child),
            port,
        };
        let limit = Instant::now() + Duration::from_secs(20);
        while TcpStream::connect((Ipv4Addr::LOCALHOST, port)).is_err() {
            let ended = running.child.as_mut().unwrap().try_wait().unwrap();
            assert!(ended.is_none(), "the executable stopped at start-up");
            assert!(Instant::now() < limit, "the executable did not start");
            std::thread::sleep(Duration::from_millis(20));
        }
        running
    }

    /// Sends raw bytes, so a test controls exactly what is on the wire.
    pub fn send(&self, head: &str) -> String {
        let mut stream = TcpStream::connect((Ipv4Addr::LOCALHOST, self.port)).unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(10)))
            .unwrap();
        stream
            .write_all(format!("{head}\r\nConnection: close\r\n\r\n").as_bytes())
            .unwrap();
        let mut answer = String::new();
        stream.read_to_string(&mut answer).unwrap();
        answer
    }

    /// Asks the process to stop with `signal` and returns what it wrote.
    #[cfg(unix)]
    pub fn stop(mut self, signal: &str) -> Output {
        let child = self.child.take().unwrap();
        let sent = Command::new("kill")
            .args([format!("-{signal}"), child.id().to_string()])
            .status()
            .unwrap();
        assert!(sent.success());
        child.wait_with_output().unwrap()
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
