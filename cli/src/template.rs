//! Problem templates for `mietc init -t`: `template/index.json` and the files it
//! lists, read from the mietc GitHub repo or from `MIETC_TEMPLATE_URL`.

use std::path::PathBuf;
use std::time::Duration;

use serde::Deserialize;

pub const DEFAULT_URL: &str = "https://raw.githubusercontent.com/mie-intel/mietc/master/template/";
pub const URL_ENV: &str = "MIETC_TEMPLATE_URL";

#[derive(Debug, Clone, Deserialize)]
pub struct TemplateInfo {
    pub name: String,
    #[serde(default)]
    pub description: String,
    pub min_mietc: String,
    pub files: Vec<String>,
}

#[derive(Debug, Deserialize)]
struct Index {
    templates: Vec<TemplateInfo>,
}

/// Where templates come from: a base URL (file URL = base + relative path) or a local folder.
#[derive(Debug, Clone)]
pub enum Source {
    Url(String),
    Dir(PathBuf),
}

impl Source {
    /// `MIETC_TEMPLATE_URL` if set, else the mietc GitHub repo.
    pub fn from_env() -> Source {
        match std::env::var(URL_ENV) {
            Ok(v) if !v.is_empty() => Source::parse(&v),
            _ => Source::Url(DEFAULT_URL.to_string()),
        }
    }

    /// An `http(s)://` value is a base URL; anything else a local folder.
    pub fn parse(value: &str) -> Source {
        if value.starts_with("http://") || value.starts_with("https://") {
            let base = if value.ends_with('/') { value.to_string() } else { format!("{value}/") };
            Source::Url(base)
        } else {
            Source::Dir(PathBuf::from(value))
        }
    }

    pub fn describe(&self) -> String {
        match self {
            Source::Url(u) => u.clone(),
            Source::Dir(d) => d.display().to_string(),
        }
    }

    /// One file, `rel` relative to the template root (`/` separators). Errors name the URL or path.
    pub fn read(&self, rel: &str) -> Result<Vec<u8>, String> {
        match self {
            Source::Url(base) => http_get(&format!("{base}{rel}"), HTTP_TIMEOUT),
            Source::Dir(dir) => {
                let path = dir.join(safe_rel_path(rel)?);
                std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))
            }
        }
    }

    pub fn index(&self) -> Result<Vec<TemplateInfo>, String> {
        let bytes = self.read("index.json")?;
        let index: Index = serde_json::from_slice(&bytes)
            .map_err(|e| format!("{}: invalid template index: {e}", self.describe()))?;
        Ok(index.templates)
    }
}

/// A stalled connection (captive portal, dropped packets) must not hang `init`.
const HTTP_TIMEOUT: Duration = Duration::from_secs(30);

fn http_get(url: &str, timeout: Duration) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(timeout)).build().into();
    let mut resp = agent.get(url).call().map_err(|e| match e {
        ureq::Error::StatusCode(code) => format!("{url}: HTTP {code}"),
        e => format!("{url}: {e}"),
    })?;
    resp.body_mut().read_to_vec().map_err(|e| format!("{url}: {e}"))
}

pub fn find<'a>(index: &'a [TemplateInfo], name: &str) -> Result<&'a TemplateInfo, String> {
    index.iter().find(|t| t.name == name).ok_or_else(|| {
        let mut names: Vec<&str> = index.iter().map(|t| t.name.as_str()).collect();
        names.sort();
        format!("no template '{name}'; available: {}", names.join(", "))
    })
}

fn parse_version(v: &str) -> Option<(u64, u64, u64)> {
    let mut it = v.trim().split('.').map(|p| p.parse::<u64>().ok());
    let r = (it.next()??, it.next()??, it.next()??);
    it.next().is_none().then_some(r)
}

/// Refuse a template that needs a newer mietc than `current`.
pub fn check_version(t: &TemplateInfo, current: &str) -> Result<(), String> {
    let min = parse_version(&t.min_mietc)
        .ok_or_else(|| format!("template '{}' has an invalid min_mietc '{}'", t.name, t.min_mietc))?;
    let cur = parse_version(current).ok_or_else(|| format!("invalid mietc version '{current}'"))?;
    if cur < min {
        return Err(format!(
            "template '{}' needs mietc {} or newer (you have {current})\n       update: https://github.com/mie-intel/mietc/releases",
            t.name, t.min_mietc
        ));
    }
    Ok(())
}

/// A template file path from the index, as a relative path that cannot leave the
/// problem folder: plain `/`-separated names only.
pub fn safe_rel_path(rel: &str) -> Result<PathBuf, String> {
    let bad = || format!("unsafe path in template index: '{rel}'");
    if rel.is_empty() || rel.contains('\\') || rel.contains(':') {
        return Err(bad());
    }
    let mut path = PathBuf::new();
    for part in rel.split('/') {
        if part.is_empty() || part == "." || part == ".." {
            return Err(bad());
        }
        path.push(part);
    }
    Ok(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn info(name: &str, min: &str) -> TemplateInfo {
        TemplateInfo { name: name.into(), description: String::new(), min_mietc: min.into(), files: vec![] }
    }

    #[test]
    fn version_check() {
        assert!(check_version(&info("mst", "0.2.0"), "0.2.0").is_ok());
        assert!(check_version(&info("mst", "0.2.0"), "0.10.0").is_ok());
        assert!(check_version(&info("mst", "0.2.0"), "1.0.0").is_ok());
        let e = check_version(&info("mst", "0.3.0"), "0.2.0").unwrap_err();
        assert!(e.contains("template 'mst' needs mietc 0.3.0 or newer (you have 0.2.0)"), "{e}");
        assert!(e.contains("https://github.com/mie-intel/mietc/releases"), "{e}");
        assert!(check_version(&info("mst", "abc"), "0.2.0").unwrap_err().contains("mst"));
    }

    #[test]
    fn index_ignores_unknown_fields() {
        let v: Index = serde_json::from_str(
            r#"{"templates":[{"name":"a","description":"d","min_mietc":"0.2.0","files":["x"],"new":1}],"extra":true}"#,
        )
        .unwrap();
        assert_eq!(v.templates[0].files, ["x"]);
    }

    #[test]
    fn find_lists_names_on_miss() {
        let idx = vec![info("mst", "0.2.0"), info("aplusb", "0.2.0")];
        assert_eq!(find(&idx, "mst").unwrap().name, "mst");
        let e = find(&idx, "nope").unwrap_err();
        assert!(e.contains("no template 'nope'") && e.contains("aplusb, mst"), "{e}");
    }

    #[test]
    fn rejects_unsafe_paths() {
        for bad in ["../x", "a/../b", "/etc/passwd", "a\\b", "C:/x", "", "a//b", "./a"] {
            assert!(safe_rel_path(bad).is_err(), "{bad}");
        }
        assert_eq!(safe_rel_path("samples/sample_1.in").unwrap(), PathBuf::from("samples").join("sample_1.in"));
    }

    #[test]
    fn dir_source_reads_files() {
        let tmp = tempfile::tempdir().unwrap();
        std::fs::write(
            tmp.path().join("index.json"),
            r#"{"templates":[{"name":"a","description":"d","min_mietc":"0.2.0","files":["x"]}]}"#,
        )
        .unwrap();
        let src = Source::Dir(tmp.path().to_path_buf());
        assert_eq!(src.index().unwrap()[0].name, "a");
        let e = src.read("a/missing").unwrap_err();
        assert!(e.contains("missing"), "{e}");
    }

    #[test]
    fn url_vs_dir_from_value() {
        assert!(matches!(Source::parse("https://example.com/t/"), Source::Url(u) if u == "https://example.com/t/"));
        assert!(matches!(Source::parse("https://example.com/t"), Source::Url(u) if u == "https://example.com/t/"));
        assert!(matches!(Source::parse("/some/dir"), Source::Dir(_)));
    }

    /// A one-thread HTTP server on 127.0.0.1: `index.json` and `a/x` exist, all else 404.
    /// With `hang`, it accepts connections and never answers.
    fn serve(hang: bool) -> String {
        use std::io::{Read, Write};
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let addr = listener.local_addr().unwrap();
        std::thread::spawn(move || {
            let mut held = Vec::new();
            for mut conn in listener.incoming().flatten() {
                if hang {
                    held.push(conn);
                    continue;
                }
                let mut buf = [0u8; 4096];
                let n = conn.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = req.split_whitespace().nth(1).unwrap_or("").to_string();
                let (status, body) = match path.as_str() {
                    "/t/index.json" => ("200 OK", r#"{"templates":[{"name":"a","description":"d","min_mietc":"0.2.0","files":["x"]}]}"#),
                    "/t/a/x" => ("200 OK", "hello"),
                    _ => ("404 Not Found", "nope"),
                };
                let _ = write!(conn, "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len());
            }
        });
        format!("http://{addr}/t")
    }

    #[test]
    fn url_source_reads_and_reports_404() {
        let src = Source::parse(&serve(false));
        assert_eq!(src.index().unwrap()[0].files, ["x"]);
        assert_eq!(src.read("a/x").unwrap(), b"hello");
        let e = src.read("a/missing").unwrap_err();
        assert!(e.contains("/t/a/missing") && e.contains("HTTP 404"), "{e}");
    }

    #[test]
    fn url_source_times_out() {
        let base = serve(true);
        let start = std::time::Instant::now();
        let e = http_get(&format!("{base}/index.json"), std::time::Duration::from_secs(1)).unwrap_err();
        assert!(start.elapsed() < std::time::Duration::from_secs(5), "took {:?}", start.elapsed());
        assert!(e.contains("/t/index.json"), "{e}");
    }
}
