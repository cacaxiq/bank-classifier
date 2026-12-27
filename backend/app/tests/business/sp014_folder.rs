//! SP-014/TC-4 with the real process, on a home folder of its own: the default
//! data folder is taken back from other accounts, and no other is.
#![cfg(unix)]

use std::fs::{self, Permissions};
use std::os::unix::fs::{symlink, PermissionsExt};
use std::path::{Path, PathBuf};

use serde_json::Value;
use tempfile::TempDir;

use crate::process::{
    child_in_terminal, command, data_folder, in_home, logged, output_within, RunningProcess,
};
use crate::sp015_store::LIMIT;

/// A home folder and the data folder the product makes in it.
fn home() -> (TempDir, PathBuf) {
    let home = data_folder();
    let folder = if cfg!(target_os = "macos") {
        "Library/Application Support/bank-classifier"
    } else {
        ".local/share/bank-classifier"
    };
    let folder = home.path().join(folder);
    fs::create_dir_all(folder.parent().unwrap()).unwrap();
    (home, folder)
}

fn mode(path: &Path) -> u32 {
    fs::metadata(path).unwrap().permissions().mode() & 0o777
}

fn set_mode(path: &Path, mode: u32) {
    fs::set_permissions(path, Permissions::from_mode(mode)).unwrap();
}

fn is_warned(output: &[u8]) -> bool {
    let lines = logged(output);
    let warnings: Vec<&Value> = lines
        .iter()
        .filter(|line| line["event"] == "warning")
        .collect();
    for warning in &warnings {
        assert_eq!(warning["cause"], "data_folder_readable_by_others");
    }
    !warnings.is_empty()
}

// SP-014/TC-4
#[test]
fn sp014_tc4_the_default_folder_is_taken_back_and_nothing_is_said() {
    let (home, folder) = home();
    // Made by the product, and left open by a copy that came back.
    for open_mode in [None, Some(0o755), Some(0o777), Some(0o704), Some(0o720)] {
        if let Some(open_mode) = open_mode {
            set_mode(&folder, open_mode);
        }
        let running = RunningProcess::spawn(in_home(command(&folder), home.path()), &folder);
        assert_eq!(mode(&folder), 0o700, "{open_mode:?}");
        assert!(!is_warned(&running.stop("INT").stdout), "{open_mode:?}");
    }
}

// SP-014/TC-4: the page opens by itself, as before the copy.
#[test]
fn sp014_tc4_the_page_opens_by_itself_after_a_copy_came_back_open() {
    let (home, folder) = home();
    fs::create_dir(&folder).unwrap();
    set_mode(&folder, 0o755);
    let opened = home.path().join("opened");
    let mut window = in_home(
        child_in_terminal("sp017_window::window_child", &folder),
        home.path(),
    );
    window
        .env("CHILD_PLATFORM", "macos")
        .env("OPENED_PAGES", &opened);
    let running = RunningProcess::spawn(window, &folder);
    assert_eq!(mode(&folder), 0o700);
    let pages = fs::read_to_string(opened).unwrap();
    assert_eq!(pages.lines().count(), 1);
    assert!(pages.trim_end().ends_with("session.html"));
    drop(running);
}

// SP-014, Behavior 7: before the lock, so before the log and the session files.
#[test]
fn sp014_tc4_the_folder_is_taken_back_before_anything_is_written_in_it() {
    let (home, folder) = home();
    let start = || in_home(command(&folder), home.path());
    let _running = RunningProcess::spawn(start(), &folder);
    set_mode(&folder, 0o777);
    // Refused at the lock: whatever is done by then was done before it.
    let output = output_within(start().spawn().unwrap(), LIMIT);
    assert_eq!(logged(&output.stdout)[0]["cause"], "already_running");
    assert_eq!(mode(&folder), 0o700);
}

// SP-014/TC-4: a folder that was chosen, also when it is the default one, and
// a link in the place of the default one.
#[test]
fn sp014_tc4_a_chosen_folder_and_a_link_stay_as_they_are() {
    let (home, folder) = home();
    fs::create_dir(&folder).unwrap();
    set_mode(&folder, 0o755);
    let mut chosen = in_home(command(&folder), home.path());
    chosen.env("BANK_CLASSIFIER_DATA_DIR", &folder);
    let output = RunningProcess::spawn(chosen, &folder).stop("INT");
    assert_eq!(mode(&folder), 0o755);
    assert!(is_warned(&output.stdout));

    let elsewhere = home.path().join("elsewhere");
    fs::rename(&folder, &elsewhere).unwrap();
    symlink(&elsewhere, &folder).unwrap();
    let linked = in_home(command(&folder), home.path());
    let output = RunningProcess::spawn(linked, &folder).stop("INT");
    assert_eq!(mode(&elsewhere), 0o755);
    assert!(is_warned(&output.stdout));
}
