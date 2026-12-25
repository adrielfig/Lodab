use std::env;
use windows_registry::CURRENT_USER;

const RUN: &str = r"Software\Microsoft\Windows\CurrentVersion\Run";

fn command() -> String {
    format!("\"{}\" --tray", env::current_exe().unwrap_or_default().display())
}

/// Whether Windows starts this very file, and not a copy of it in another folder.
pub fn is_on() -> bool {
    CURRENT_USER.open(RUN).and_then(|run| run.get_string("Lodab")).is_ok_and(|c| c == command())
}

/// Returns whether it is on afterwards.
pub fn set(on: bool) -> bool {
    if let Ok(run) = CURRENT_USER.create(RUN) {
        let _ = if on { run.set_string("Lodab", command()) } else { run.remove_value("Lodab") };
    }
    is_on()
}
