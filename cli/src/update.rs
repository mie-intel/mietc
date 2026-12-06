//! `mietc update`: install a mietc release from GitHub, checked against its SHA256SUMS.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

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

/// Test hook: force the install kind (`deb`, `binary` or `windows`).
const KIND_ENV: &str = "MIETC_UPDATE_KIND";

fn install_kind(exe: &Path) -> InstallKind {
    match std::env::var(KIND_ENV).as_deref() {
        Ok("deb") => return InstallKind::Deb,
        Ok("binary") => return InstallKind::Binary,
        Ok("windows") => return InstallKind::Windows,
        _ => {}
    }
    if cfg!(windows) {
        return InstallKind::Windows;
    }
    let owned = Command::new("dpkg")
        .arg("-S")
        .arg(exe)
        .output()
        .map(|o| o.status.success() && deb_owned(&String::from_utf8_lossy(&o.stdout)))
        .unwrap_or(false);
    if owned { InstallKind::Deb } else { InstallKind::Binary }
}

fn download(rel: &Release, name: &str) -> Result<Vec<u8>, String> {
    let asset = rel.assets.iter().find(|a| a.name == name).ok_or_else(|| predates(rel))?;
    crate::http::get(&asset.url, crate::http::TIMEOUT).map_err(|e| format!("downloading {name}: {e}"))
}

fn predates(rel: &Release) -> String {
    format!("mietc {} predates mietc update; download it from {}", rel.version, rel.html_url)
}

fn cannot_write(dir: &Path, e: impl std::fmt::Display) -> String {
    format!("cannot write {}: {e} (run with the rights to change it)", dir.display())
}

/// `mietc update [version] [--check]`.
pub fn run(version_arg: Option<&str>, check: bool) -> Result<u8, String> {
    let wanted = match version_arg {
        Some(s) => Some(crate::version::from_tag(s).ok_or_else(|| format!("invalid version '{s}' (expected e.g. 0.2.0)"))?),
        None => None,
    };
    let current = env!("CARGO_PKG_VERSION");
    let rel = fetch_release(&api_base(), wanted.as_deref())?;
    if check {
        let label = if wanted.is_some() { "available" } else { "latest" };
        println!("current {current}, {label} {}", rel.version);
        return Ok(0);
    }
    if rel.version == current {
        println!("mietc {current} is already installed");
        return Ok(0);
    }
    // GitHub's "latest" is the most recently published release, which can be older
    // (a backport, or a local build ahead of the last release): never go down unasked.
    if wanted.is_none() && crate::version::parse(&rel.version) < crate::version::parse(current) {
        println!("mietc {current} is newer than the latest release {}", rel.version);
        return Ok(0);
    }
    check_arch(std::env::consts::ARCH)?;
    if !rel.assets.iter().any(|a| a.name == "SHA256SUMS") {
        return Err(predates(&rel));
    }

    let exe = std::env::current_exe().map_err(|e| format!("cannot find the running mietc: {e}"))?;
    let kind = install_kind(&exe);
    let name = asset_name(kind, &rel.version);
    if !rel.assets.iter().any(|a| a.name == name) {
        return Err(predates(&rel));
    }
    let sums = parse_sums(&String::from_utf8_lossy(&download(&rel, "SHA256SUMS")?));
    let bytes = download(&rel, &name)?;
    verify(&bytes, &name, &sums)?;

    let code = match kind {
        InstallKind::Deb => install_deb(&name, &bytes)?,
        InstallKind::Binary | InstallKind::Windows => {
            replace_exe(&exe, &bytes, kind)?;
            0
        }
    };
    if code == 0 {
        println!("updated mietc {current} -> {}", rel.version);
        println!("what's new: https://mietc.mieintel.dev/updates/v{}/", rel.version.replace('.', "-"));
    }
    Ok(code)
}

/// Release builds exist for x86_64 only; replacing another CPU's mietc with one
/// would leave a binary that cannot run (nor update itself back).
fn check_arch(arch: &str) -> Result<(), String> {
    if arch == "x86_64" {
        return Ok(());
    }
    Err(format!("mietc releases are built for x86_64 only, this machine is {arch}: build it from source instead"))
}

/// A new, randomly named folder only this user can enter (0700 on unix), so nobody
/// can swap the checked .deb before apt reads it.
fn deb_staging_dir() -> Result<tempfile::TempDir, String> {
    let mut b = tempfile::Builder::new();
    b.prefix("mietc-update-");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        b.permissions(fs::Permissions::from_mode(0o700));
    }
    b.tempdir()
        .map_err(|e| cannot_write(&std::env::temp_dir(), e))
}

/// Hand the .deb to apt, so dpkg records the new version.
fn install_deb(name: &str, bytes: &[u8]) -> Result<u8, String> {
    let staging = deb_staging_dir()?;
    let dir = staging.path().to_path_buf();
    let deb = dir.join(name);
    let write_new = |path: &Path| -> std::io::Result<()> {
        use std::io::Write;
        fs::OpenOptions::new().write(true).create_new(true).open(path)?.write_all(bytes)
    };
    let result = write_new(&deb).map_err(|e| cannot_write(&dir, e)).and_then(|()| {
        println!("running: sudo apt install {}", deb.display());
        Command::new("sudo")
            .args(["apt", "install"])
            .arg(&deb)
            .status()
            .map_err(|e| format!("running sudo apt install: {e}"))
    });
    drop(staging);
    Ok(match result?.code() {
        Some(0) => 0,
        _ => 1,
    })
}

/// Put `bytes` in place of the running executable. The new file is written next to
/// it first, so a failure leaves the old one untouched.
fn replace_exe(exe: &Path, bytes: &[u8], kind: InstallKind) -> Result<(), String> {
    let dir = exe.parent().map(Path::to_path_buf).unwrap_or_else(|| PathBuf::from("."));
    let tmp = dir.join(if kind == InstallKind::Windows { ".mietc-update-tmp.exe" } else { ".mietc-update-tmp" });
    let result = (|| {
        fs::write(&tmp, bytes).map_err(|e| cannot_write(&dir, e))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            fs::set_permissions(&tmp, fs::Permissions::from_mode(0o755)).map_err(|e| cannot_write(&dir, e))?;
        }
        swap(&tmp, exe, kind).map_err(|e| cannot_write(&dir, e))
    })();
    let _ = fs::remove_file(&tmp);
    result
}

#[cfg(windows)]
fn swap(new: &Path, _exe: &Path, _kind: InstallKind) -> std::io::Result<()> {
    // A running .exe cannot be overwritten, only moved aside: self_replace does that.
    self_replace::self_replace(new)
}

#[cfg(not(windows))]
fn swap(new: &Path, exe: &Path, _kind: InstallKind) -> std::io::Result<()> {
    fs::rename(new, exe)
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

    #[test]
    fn only_x86_64_has_release_builds() {
        assert!(check_arch("x86_64").is_ok());
        let e = check_arch("aarch64").unwrap_err();
        assert!(e.contains("aarch64") && e.contains("build it from source"), "{e}");
    }

    #[cfg(unix)]
    #[test]
    fn deb_staging_dir_is_fresh_and_private() {
        use std::os::unix::fs::PermissionsExt;
        let a = deb_staging_dir().unwrap();
        let b = deb_staging_dir().unwrap();
        assert_ne!(a.path(), b.path());
        assert_eq!(fs::metadata(a.path()).unwrap().permissions().mode() & 0o777, 0o700);
    }
}
