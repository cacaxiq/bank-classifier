//! The ways the person or the system asks the process to stop (SP-002,
//! Behavior 1b; SP-017, Behavior 6). Nothing here is common to the systems.

use std::io;
use std::time::Duration;

/// How long the requests in progress get after the first request to stop.
/// Windows ends the process about 5 seconds after its window is closed.
#[cfg(windows)]
pub const STOP_DEADLINE: Duration = Duration::from_secs(3);
#[cfg(not(windows))]
pub const STOP_DEADLINE: Duration = Duration::from_secs(5);

/// How long a start waits for an instance that is stopping: its deadline, and
/// what it does after that.
pub const OTHER_STOP_LIMIT: Duration = STOP_DEADLINE.saturating_add(Duration::from_secs(3));

#[cfg(unix)]
pub struct StopSignals {
    interrupt: tokio::signal::unix::Signal,
    terminate: tokio::signal::unix::Signal,
    /// The window is gone. Nothing without one: `nohup` starts a program with
    /// this signal ignored, and listening to it would undo that.
    hangup: Option<tokio::signal::unix::Signal>,
}

#[cfg(unix)]
impl StopSignals {
    /// Listens from now on, inside a runtime.
    pub fn listen(in_window: bool) -> io::Result<Self> {
        use tokio::signal::unix::{signal, SignalKind};
        Ok(StopSignals {
            interrupt: signal(SignalKind::interrupt())?,
            terminate: signal(SignalKind::terminate())?,
            hangup: in_window
                .then(|| signal(SignalKind::hangup()))
                .transpose()?,
        })
    }

    /// The first request to stop, whatever it is.
    pub async fn first(&mut self) {
        let hangup = async {
            match &mut self.hangup {
                Some(hangup) => hangup.recv().await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            _ = self.interrupt.recv() => {}
            _ = self.terminate.recv() => {}
            _ = hangup => {}
        }
    }

    /// Somebody does not want to wait. Not a window that is gone: the terminal
    /// and its shell may both say so, for the same window.
    pub async fn again(&mut self) {
        tokio::select! {
            _ = self.interrupt.recv() => {}
            _ = self.terminate.recv() => {}
        }
    }
}

/// While these are listened to, Windows is not answered when the window is
/// closed or the session ends, and gives the process its time.
#[cfg(windows)]
pub struct StopSignals {
    interrupt: tokio::signal::windows::CtrlC,
    close: tokio::signal::windows::CtrlClose,
    logoff: tokio::signal::windows::CtrlLogoff,
    shutdown: tokio::signal::windows::CtrlShutdown,
}

#[cfg(windows)]
impl StopSignals {
    /// Listens from now on, inside a runtime. A process without a window is
    /// never told that it was closed.
    pub fn listen(_in_window: bool) -> io::Result<Self> {
        use tokio::signal::windows::{ctrl_c, ctrl_close, ctrl_logoff, ctrl_shutdown};
        Ok(StopSignals {
            interrupt: ctrl_c()?,
            close: ctrl_close()?,
            logoff: ctrl_logoff()?,
            shutdown: ctrl_shutdown()?,
        })
    }

    /// The first request to stop, whatever it is.
    pub async fn first(&mut self) {
        tokio::select! {
            _ = self.interrupt.recv() => {}
            _ = self.close.recv() => {}
            _ = self.logoff.recv() => {}
            _ = self.shutdown.recv() => {}
        }
    }

    /// Somebody does not want to wait.
    pub async fn again(&mut self) {
        self.interrupt.recv().await;
    }
}
