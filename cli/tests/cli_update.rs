//! `mietc update` against a fake release server, run on a copy of the built binary.
mod common;
use common::*;
use sha2::{Digest, Sha256};
use std::fs;
use std::path::PathBuf;
use std::process::{Command, Output};

const NEW: &[u8] = b"new mietc";

/// The release's plain binary for the OS running the tests.
fn asset() -> &'static str {
    if cfg!(windows) {
        "mietc-x86_64-pc-windows-msvc.exe"
    } else if cfg!(target_os = "macos") {
        "mietc-aarch64-apple-darwin"
    } else {
        "mietc-x86_64-unknown-linux-gnu"
    }
}

fn sums(body: &[u8]) -> Vec<u8> {
    format!("{:x}  {}\n", Sha256::digest(body), asset()).into_bytes()
}

/// A release `tag` whose assets are SHA256SUMS (unless `with_sums` is false) and the binary.
fn release(base: &str, tag: &str, with_sums: bool) -> Vec<u8> {
    let mut assets = vec![format!(r#"{{"name":"{}","browser_download_url":"{base}/dl/bin"}}"#, asset())];
    if with_sums {
        assets.push(format!(r#"{{"name":"SHA256SUMS","browser_download_url":"{base}/dl/SHA256SUMS"}}"#));
    }
    format!(r#"{{"tag_name":"{tag}","html_url":"https://example/{tag}","assets":[{}]}}"#, assets.join(",")).into_bytes()
}

/// A copy of the mietc binary in a fresh temp dir.
fn copy_of_mietc() -> (tempfile::TempDir, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let exe = tmp.path().join(if cfg!(windows) { "mietc.exe" } else { "mietc" });
    fs::copy(assert_cmd::cargo::cargo_bin("mietc"), &exe).unwrap();
    (tmp, exe)
}

fn run(exe: &PathBuf, base: &str, args: &[&str]) -> Output {
    let mut c = Command::new(exe);
    c.args(["--color", "never", "update"]).args(args).env("MIETC_RELEASE_API", format!("{base}/r"));
    if !cfg!(windows) {
        c.env("MIETC_UPDATE_KIND", "binary");
    }
    c.output().unwrap()
}

fn standard(base: &str, sums_body: Vec<u8>) -> Vec<(String, u16, Vec<u8>)> {
    vec![
        ("/r/latest".into(), 200, release(base, "mietc-v9.9.9", true)),
        // The running version, for `mietc update <current version>`.
        (format!("/r/tags/mietc-v{}", env!("CARGO_PKG_VERSION")), 200, release(base, &format!("mietc-v{}", env!("CARGO_PKG_VERSION")), true)),
        ("/dl/bin".into(), 200, NEW.to_vec()),
        ("/dl/SHA256SUMS".into(), 200, sums_body),
    ]
}

#[test]
fn update_replaces_binary() {
    let (base, _) = serve(|b| standard(b, sums(NEW)));
    let (_t, exe) = copy_of_mietc();
    let o = run(&exe, &base, &[]);
    assert!(o.status.success(), "{}{}", stdout(&o), stderr(&o));
    let out = stdout(&o);
    assert!(out.contains(&format!("updated mietc {} -> 9.9.9", env!("CARGO_PKG_VERSION"))), "{out}");
    assert!(out.contains("https://mietc.mieintel.dev/updates/v9-9-9/"), "{out}");
    assert_eq!(fs::read(&exe).unwrap(), NEW);
}

#[test]
fn update_check_changes_nothing() {
    let (base, seen) = serve(|b| standard(b, sums(NEW)));
    let (_t, exe) = copy_of_mietc();
    let before = fs::read(&exe).unwrap();
    let o = run(&exe, &base, &["--check"]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(stdout(&o).contains(&format!("current {}, latest 9.9.9", env!("CARGO_PKG_VERSION"))), "{}", stdout(&o));
    assert_eq!(fs::read(&exe).unwrap(), before);
    assert!(!seen.lock().unwrap().iter().any(|p| p.starts_with("/dl/")));
}

#[test]
fn update_checksum_mismatch() {
    let (base, _) = serve(|b| standard(b, sums(b"something else")));
    let (t, exe) = copy_of_mietc();
    let before = fs::read(&exe).unwrap();
    let o = run(&exe, &base, &[]);
    assert!(!o.status.success());
    assert!(stderr(&o).contains("checksum mismatch"), "{}", stderr(&o));
    assert_eq!(fs::read(&exe).unwrap(), before);
    let names: Vec<_> = fs::read_dir(t.path()).unwrap().flatten().map(|e| e.file_name()).collect();
    assert_eq!(names.len(), 1, "left behind: {names:?}");
}

#[test]
fn update_same_version() {
    let (base, seen) = serve(|b| standard(b, sums(NEW)));
    let (_t, exe) = copy_of_mietc();
    let o = run(&exe, &base, &[env!("CARGO_PKG_VERSION")]);
    assert!(o.status.success(), "{}", stderr(&o));
    assert!(stdout(&o).contains("is already installed"), "{}", stdout(&o));
    assert!(!seen.lock().unwrap().iter().any(|p| p.starts_with("/dl/")));
}

#[test]
fn update_predates() {
    let (base, _) = serve(|b| {
        vec![
            ("/r/latest".into(), 200, release(b, "mietc-v9.9.9", false)),
            ("/dl/bin".into(), 200, NEW.to_vec()),
        ]
    });
    let (_t, exe) = copy_of_mietc();
    let o = run(&exe, &base, &[]);
    assert!(!o.status.success());
    let err = stderr(&o);
    assert!(err.contains("9.9.9 predates mietc update") && err.contains("https://example/mietc-v9.9.9"), "{err}");
}

#[test]
fn update_invalid_version() {
    let (base, seen) = serve(|b| standard(b, sums(NEW)));
    let (_t, exe) = copy_of_mietc();
    let o = run(&exe, &base, &["latest-ish"]);
    assert!(!o.status.success());
    assert!(stderr(&o).contains("invalid version 'latest-ish'"), "{}", stderr(&o));
    assert!(seen.lock().unwrap().is_empty());
}

#[cfg(unix)]
#[test]
fn update_readonly_dir() {
    use std::os::unix::fs::PermissionsExt;
    let (base, _) = serve(|b| standard(b, sums(NEW)));
    let (t, exe) = copy_of_mietc();
    let before = fs::read(&exe).unwrap();
    fs::set_permissions(t.path(), fs::Permissions::from_mode(0o555)).unwrap();
    let o = run(&exe, &base, &[]);
    fs::set_permissions(t.path(), fs::Permissions::from_mode(0o755)).unwrap();
    assert!(!o.status.success());
    assert!(stderr(&o).contains("cannot write"), "{}", stderr(&o));
    assert_eq!(fs::read(&exe).unwrap(), before);
}

#[test]
fn update_does_not_downgrade_unasked() {
    let (base, seen) = serve(|b| {
        let mut r = standard(b, sums(NEW));
        r[0] = ("/r/latest".into(), 200, release(b, "mietc-v0.1.5", true));
        r
    });
    let (_t, exe) = copy_of_mietc();
    let before = fs::read(&exe).unwrap();
    let o = run(&exe, &base, &[]);
    assert!(o.status.success(), "{}", stderr(&o));
    let out = stdout(&o);
    assert!(out.contains(&format!("mietc {} is newer than the latest release 0.1.5", env!("CARGO_PKG_VERSION"))), "{out}");
    assert_eq!(fs::read(&exe).unwrap(), before);
    assert!(!seen.lock().unwrap().iter().any(|p| p.starts_with("/dl/")));
}
