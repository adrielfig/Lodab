use crate::SharedState;
use serde_json::Value;
use std::{
    env,
    error::Error,
    fs,
    path::PathBuf,
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};
use windows::{
    Foundation::Uri,
    Security::Cryptography::{
        Core::{HashAlgorithmNames, HashAlgorithmProvider},
        CryptographicBuffer,
    },
    Web::Http::HttpClient,
    core::{Array, HSTRING},
};
use windows_sys::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_NULL};

pub const DOWNLOAD_PAGE: &str = "https://github.com/adrielfig/Lodab/releases/latest";
const RELEASES: &str = "https://github.com/adrielfig/Lodab/releases";
const PROGRAM: &str = if cfg!(target_arch = "x86") {
    "Lodab-x86.exe"
} else if cfg!(target_arch = "aarch64") {
    "Lodab-arm64.exe"
} else {
    "Lodab.exe"
};
const DAY: u64 = 24 * 60 * 60;

#[derive(Default)]
pub enum Update {
    #[default]
    NotChecked,
    Checking,
    Latest,
    Available(String),
    Downloading,
    /// Used from the next start on.
    Installed(String),
    /// Lodab could not replace its own file, so the user has to.
    NotInstalled(String),
    Failed,
}

/// Looks for a new version once a day, while the user wants it to.
pub fn run_daily(state: SharedState, tray_window: usize) {
    thread::sleep(Duration::from_secs(5)); // the program this one replaced may still be closing
    loop {
        let _ = fs::remove_file(program_file("old"));
        let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
        let due = {
            let settings = &state.lock().unwrap().settings;
            settings.auto_update && now.abs_diff(settings.update_checked) >= DAY
        };
        if due {
            update(&state, true);
            let mut state = state.lock().unwrap();
            if !matches!(state.update, Update::Failed) {
                state.settings.update_checked = now;
                let _ = state.settings.save();
            }
            // Wakes up the main thread, which restarts Lodab if there is a new version.
            unsafe { PostMessageW(tray_window as _, WM_NULL, 0, 0) };
        }
        thread::sleep(Duration::from_secs(60 * 60));
    }
}

/// Asks GitHub for the latest version. This is the only thing Lodab uses the internet for.
pub fn update(state: &SharedState, install: bool) {
    let show = |update| {
        let mut state = state.lock().unwrap();
        state.update = update;
        if let Some(window) = &state.window {
            window.request_repaint();
        }
    };
    {
        let update = &mut state.lock().unwrap().update;
        if matches!(update, Update::Checking | Update::Downloading | Update::Installed(_)) {
            return;
        }
        *update = Update::Checking;
    }
    let Ok(release) = last_release() else { return show(Update::Failed) };
    let Some(version) = release["version"].as_str().map(str::to_string) else {
        return show(Update::Failed);
    };
    if !is_newer(&version, env!("CARGO_PKG_VERSION")) {
        return show(Update::Latest);
    }
    if !install {
        return show(Update::Available(version));
    }
    show(Update::Downloading);
    if download(&release).is_err() {
        let _ = fs::remove_file(program_file("new"));
        return show(Update::NotInstalled(version));
    }

    // Windows lets a running program be renamed, but not overwritten. Locking the state keeps
    // Lodab from exiting in the middle of it.
    let mut state = state.lock().unwrap();
    let (new, current, old) = (program_file("new"), program_file(""), program_file("old"));
    let mut result = fs::rename(&current, &old);
    if result.is_ok() {
        result = fs::rename(&new, &current);
        if result.is_err() {
            let _ = fs::rename(&old, &current);
        }
    }
    state.update = match result {
        Ok(()) => Update::Installed(version),
        Err(_) => Update::NotInstalled(version),
    };
}

/// Reads the file that scripts/build.ps1 writes about each version. The API of GitHub would tell
/// the same, but refuses to when many people share an address.
fn last_release() -> Result<Value, Box<dyn Error>> {
    let url = HSTRING::from(format!("{RELEASES}/latest/download/latest.json"));
    let answer = HttpClient::new()?.GetStringAsync(&Uri::CreateUri(&url)?)?.join()?;
    Ok(serde_json::from_str(&answer.to_string())?)
}

/// Puts the new program next to the current one.
fn download(release: &Value) -> Result<(), Box<dyn Error>> {
    // winget refuses to update or remove a program that is not the one it installed.
    if program_file("").to_string_lossy().contains(r"\WinGet\") {
        return Err("installed by winget".into());
    }
    let version = release["version"].as_str().unwrap_or_default();
    let url = HSTRING::from(format!("{RELEASES}/download/v{version}/{PROGRAM}"));
    let content = HttpClient::new()?.GetBufferAsync(&Uri::CreateUri(&url)?)?.join()?;

    let sha256 = HashAlgorithmProvider::OpenAlgorithm(&HashAlgorithmNames::Sha256()?)?;
    let hash = CryptographicBuffer::EncodeToHexString(&sha256.HashData(&content)?)?;
    if release["sha256"][PROGRAM] != hash.to_string() {
        return Err("damaged file".into());
    }
    let mut bytes = Array::new();
    CryptographicBuffer::CopyToByteArray(&content, &mut bytes)?;
    Ok(fs::write(program_file("new"), &bytes[..])?)
}

/// This very program, or the file next to it with one more extension.
fn program_file(extension: &str) -> PathBuf {
    let mut file = env::current_exe().unwrap_or_default();
    file.add_extension(extension);
    file
}

fn is_newer(version: &str, than: &str) -> bool {
    let numbers = |v: &str| v.split('.').map(|n| n.parse().unwrap_or(0)).collect::<Vec<u32>>();
    numbers(version) > numbers(than)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compares_versions_as_numbers() {
        assert!(is_newer("1.10.0", "1.9.3"));
        assert!(!is_newer("1.3.0", "1.3.0"));
        assert!(!is_newer("1.2.0", "1.3.0"));
    }

    /// Needs the internet: `cargo test -- --ignored`
    #[test]
    #[ignore]
    fn downloads_the_last_release() {
        let mut release = last_release().unwrap();
        download(&release).unwrap();
        assert!(fs::read(program_file("new")).unwrap().starts_with(b"MZ"));
        fs::remove_file(program_file("new")).unwrap();

        release["sha256"][PROGRAM] = "0".into();
        assert!(download(&release).is_err());
        assert!(!program_file("new").exists());
    }
}
