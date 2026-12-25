use windows::{
    Foundation::Uri,
    Web::Http::HttpClient,
    core::{Result, h},
};

pub const DOWNLOAD_PAGE: &str = "https://github.com/adrielfig/Lodab/releases/latest";

#[derive(Default)]
pub enum Update {
    #[default]
    NotChecked,
    Checking,
    Latest,
    Available(String),
    Failed,
}

/// Asks GitHub for the last version. This is the only thing Lodab uses the internet for.
pub fn check() -> Update {
    let Ok(answer) = download() else { return Update::Failed };
    let release: serde_json::Value = serde_json::from_str(&answer).unwrap_or_default();
    match release["tag_name"].as_str().map(|tag| tag.trim_start_matches('v')) {
        Some(version) if is_newer(version, env!("CARGO_PKG_VERSION")) => {
            Update::Available(version.into())
        }
        Some(_) => Update::Latest,
        None => Update::Failed,
    }
}

fn download() -> Result<String> {
    let client = HttpClient::new()?;
    client.DefaultRequestHeaders()?.UserAgent()?.ParseAdd(h!("Lodab"))?; // GitHub requires one
    let url = h!("https://api.github.com/repos/adrielfig/Lodab/releases/latest");
    Ok(client.GetStringAsync(&Uri::CreateUri(url)?)?.join()?.to_string())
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
    fn github_answers() {
        assert!(!matches!(check(), Update::Failed));
    }
}
