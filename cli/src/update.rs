//! `mietc update`: install a mietc release from GitHub, checked against its SHA256SUMS.

use std::collections::HashMap;

use serde::Deserialize;

pub const DEFAULT_API: &str = "https://api.github.com/repos/mie-intel/mietc/releases";
pub const API_ENV: &str = "MIETC_RELEASE_API";
const RELEASES_PAGE: &str = "https://github.com/mie-intel/mietc/releases";

#[derive(Debug, Clone)]
pub struct Asset {
    pub name: String,
    pub url: String,
}

#[derive(Debug, Clone)]
pub struct Release {
    /// `x.y.z`, from the tag.
    pub version: String,
    pub html_url: String,
    pub assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct ApiAsset {
    name: String,
    browser_download_url: String,
}

#[derive(Deserialize)]
struct ApiRelease {
    tag_name: String,
    html_url: String,
    #[serde(default)]
    assets: Vec<ApiAsset>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InstallKind {
    /// The binary belongs to the `mietc` Debian package.
    Deb,
    /// A plain Linux binary (from the tarball).
    Binary,
    Windows,
}

pub fn api_base() -> String {
    let v = std::env::var(API_ENV).ok().filter(|v| !v.is_empty()).unwrap_or_else(|| DEFAULT_API.to_string());
    v.trim_end_matches('/').to_string()
}

/// The release for `version` (`x.y.z`), or the latest one.
pub fn fetch_release(base: &str, version: Option<&str>) -> Result<Release, String> {
    let url = match version {
        Some(v) => format!("{base}/tags/mietc-v{v}"),
        None => format!("{base}/latest"),
    };
    let bytes = crate::http::get(&url, crate::http::TIMEOUT).map_err(|e| match (e.status, version) {
        (Some(403) | Some(429), _) => "GitHub API rate limit reached, try again later".to_string(),
        (Some(404), Some(v)) => format!("no release mietc-v{v}; see {RELEASES_PAGE}"),
        _ => format!("cannot fetch release information: {e}"),
    })?;
    let r: ApiRelease = serde_json::from_slice(&bytes).map_err(|e| format!("{url}: unexpected answer: {e}"))?;
    let version = crate::version::from_tag(&r.tag_name)
        .ok_or_else(|| format!("{url}: release tag '{}' is not a mietc version", r.tag_name))?;
    Ok(Release {
        version,
        html_url: r.html_url,
        assets: r.assets.into_iter().map(|a| Asset { name: a.name, url: a.browser_download_url }).collect(),
    })
}

pub fn asset_name(kind: InstallKind, version: &str) -> String {
    match kind {
        InstallKind::Deb => format!("mietc_{version}-1_amd64.deb"),
        InstallKind::Binary => "mietc-x86_64-unknown-linux-gnu".to_string(),
        InstallKind::Windows => "mietc-x86_64-pc-windows-msvc.exe".to_string(),
    }
}

/// `SHA256SUMS` lines (`<hex>  <name>`, `*name` for binary mode) as name -> hex.
pub fn parse_sums(text: &str) -> HashMap<String, String> {
    text.lines()
        .filter_map(|l| {
            let (hex, name) = l.trim().split_once(char::is_whitespace)?;
            let name = name.trim_start();
            let name = name.strip_prefix('*').unwrap_or(name);
            Some((name.to_string(), hex.to_ascii_lowercase()))
        })
        .collect()
}

pub fn verify(bytes: &[u8], name: &str, sums: &HashMap<String, String>) -> Result<(), String> {
    use sha2::{Digest, Sha256};
    let want = sums.get(name).ok_or_else(|| format!("SHA256SUMS has no entry for {name}"))?;
    let got = format!("{:x}", Sha256::digest(bytes));
    if &got != want {
        return Err(format!("checksum mismatch for {name}: the download is corrupt or was changed"));
    }
    Ok(())
}

/// Whether `dpkg -S <exe>` output says the file belongs to the mietc package.
pub fn deb_owned(dpkg_s_output: &str) -> bool {
    dpkg_s_output.lines().any(|l| l.starts_with("mietc:"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::http::fake;
    use sha2::{Digest, Sha256};

    #[test]
    fn asset_names() {
        assert_eq!(asset_name(InstallKind::Deb, "0.3.0"), "mietc_0.3.0-1_amd64.deb");
        assert_eq!(asset_name(InstallKind::Binary, "0.3.0"), "mietc-x86_64-unknown-linux-gnu");
        assert_eq!(asset_name(InstallKind::Windows, "0.3.0"), "mietc-x86_64-pc-windows-msvc.exe");
    }

    #[test]
    fn sums_parse_and_verify() {
        let hex = format!("{:x}", Sha256::digest(b"abc"));
        let sums = parse_sums(&format!("{hex}  a.bin\n{hex} *b.exe\n\n"));
        assert_eq!(sums.get("a.bin"), Some(&hex));
        assert_eq!(sums.get("b.exe"), Some(&hex));
        assert!(verify(b"abc", "a.bin", &sums).is_ok());
        assert!(verify(b"abd", "a.bin", &sums).unwrap_err().contains("checksum mismatch for a.bin"));
        assert!(verify(b"abc", "c", &sums).unwrap_err().contains("c"));
    }

    #[test]
    fn dpkg_owner() {
        assert!(deb_owned("mietc: /usr/bin/mietc\n"));
        assert!(!deb_owned("dpkg-query: no path found matching pattern /tmp/x\n"));
        assert!(!deb_owned("other: /usr/bin/mietc\n"));
    }

    fn release_json(tag: &str, base: &str) -> Vec<u8> {
        format!(
            r#"{{"tag_name":"{tag}","html_url":"https://example/{tag}","assets":[{{"name":"SHA256SUMS","browser_download_url":"{base}/dl/SHA256SUMS"}}],"other":1}}"#
        )
        .into_bytes()
    }

    #[test]
    fn fetch_latest_tag_404_and_rate_limit() {
        let routes = vec![
            ("/r/latest".to_string(), 200, release_json("mietc-v0.3.0", "http://x")),
            ("/r/tags/mietc-v0.2.5".to_string(), 200, release_json("mietc-v0.2.5", "http://x")),
            ("/limited/latest".to_string(), 403, b"rate limited".to_vec()),
        ];
        let s = fake::serve(routes, false);
        let base = format!("{}/r", s.base);
        let r = fetch_release(&base, None).unwrap();
        assert_eq!((r.version.as_str(), r.assets[0].name.as_str()), ("0.3.0", "SHA256SUMS"));
        assert_eq!(r.assets[0].url, "http://x/dl/SHA256SUMS");
        assert_eq!(fetch_release(&base, Some("0.2.5")).unwrap().version, "0.2.5");
        let e = fetch_release(&base, Some("0.9.9")).unwrap_err();
        assert!(e.contains("no release mietc-v0.9.9") && e.contains(RELEASES_PAGE), "{e}");
        let e = fetch_release(&format!("{}/limited", s.base), None).unwrap_err();
        assert!(e.contains("GitHub API rate limit reached"), "{e}");
        assert!(s.seen.lock().unwrap().contains(&"/r/tags/mietc-v0.9.9".to_string()));
    }
}
