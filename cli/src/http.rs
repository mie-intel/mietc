//! Small blocking HTTP GET used by `init -t` and `update`.

use std::time::Duration;

/// A stalled connection (captive portal, dropped packets) must not hang mietc.
pub const TIMEOUT: Duration = Duration::from_secs(30);

#[derive(Debug)]
pub struct HttpError {
    /// The HTTP status, when the server answered with an error status.
    pub status: Option<u16>,
    /// `<url>: <what went wrong>`.
    pub msg: String,
}

impl std::fmt::Display for HttpError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.msg)
    }
}

pub fn get(url: &str, timeout: Duration) -> Result<Vec<u8>, HttpError> {
    let agent: ureq::Agent = ureq::Agent::config_builder().timeout_global(Some(timeout)).build().into();
    let mut resp = agent
        .get(url)
        .header("User-Agent", concat!("mietc/", env!("CARGO_PKG_VERSION")))
        .call()
        .map_err(|e| match e {
            ureq::Error::StatusCode(code) => HttpError { status: Some(code), msg: format!("{url}: HTTP {code}") },
            e => HttpError { status: None, msg: format!("{url}: {e}") },
        })?;
    resp.body_mut()
        .with_config()
        .limit(64 * 1024 * 1024)
        .read_to_vec()
        .map_err(|e| HttpError { status: None, msg: format!("{url}: {e}") })
}

/// A local HTTP server for tests: answers each path from `routes` (others 404)
/// and records every requested path.
#[cfg(test)]
pub mod fake {
    use std::io::{Read, Write};
    use std::sync::{Arc, Mutex};

    pub struct Server {
        pub base: String,
        pub seen: Arc<Mutex<Vec<String>>>,
    }

    /// `routes`: (path, status, body). With `hang`, connections are accepted and never answered.
    pub fn serve(routes: Vec<(String, u16, Vec<u8>)>, hang: bool) -> Server {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            let mut held = Vec::new();
            for mut conn in listener.incoming().flatten() {
                if hang {
                    held.push(conn);
                    continue;
                }
                let mut buf = [0u8; 8192];
                let n = conn.read(&mut buf).unwrap_or(0);
                let req = String::from_utf8_lossy(&buf[..n]).to_string();
                let path = req.split_whitespace().nth(1).unwrap_or("").to_string();
                log.lock().unwrap().push(path.clone());
                let (status, body) = routes
                    .iter()
                    .find(|r| r.0 == path)
                    .map(|r| (r.1, r.2.clone()))
                    .unwrap_or((404, b"not found".to_vec()));
                let _ = write!(conn, "HTTP/1.1 {status} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n", body.len());
                let _ = conn.write_all(&body);
            }
        });
        Server { base, seen }
    }
}
