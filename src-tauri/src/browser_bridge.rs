//! Odbiera od rozszerzenia przeglądarki domenę aktywnej karty.
//! Nasłuchuje tylko na 127.0.0.1 i tylko po włączeniu w Ustawieniach.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::Arc;
use std::time::Duration;

use parking_lot::Mutex;
use serde::Deserialize;

use crate::browser::is_browser_exe;
use crate::state::AppState;

pub const PORT: u16 = 47653;
const MAX_REQUEST: usize = 16 * 1024;

#[derive(Debug, Clone, Deserialize, PartialEq)]
pub struct TabReport {
    pub host: String,
    pub title: String,
}

#[derive(Default)]
pub struct BrowserTab(Mutex<Option<TabReport>>);

impl BrowserTab {
    pub fn set(&self, tab: Option<TabReport>) {
        *self.0.lock() = tab;
    }

    /// Domena, o ile zgłoszona karta to ta widoczna w oknie. Porównanie tytułów
    /// odróżnia przeglądarki od siebie i odrzuca nieaktualne zgłoszenia.
    pub fn host_for(&self, exe: &str, window_title: &str) -> Option<String> {
        if !is_browser_exe(&exe.to_lowercase()) {
            return None;
        }
        let guard = self.0.lock();
        let tab = guard.as_ref()?;
        let title = tab.title.trim();
        (!title.is_empty() && window_title.trim().starts_with(title)).then(|| tab.host.clone())
    }
}

struct Reply {
    status: &'static str,
    origin: Option<String>,
    tab: Option<TabReport>,
}

/// Strony WWW nie mogą podrobić nagłówka Origin, więc przyjmujemy tylko rozszerzenia.
fn handle(request: &str) -> Reply {
    let deny = |status| Reply { status, origin: None, tab: None };
    let (head, body) = request.split_once("\r\n\r\n").unwrap_or((request, ""));
    let mut lines = head.lines();
    let start = lines.next().unwrap_or("");
    let header = |name: &str| {
        head.lines().skip(1).find_map(|l| {
            let (k, v) = l.split_once(':')?;
            k.trim().eq_ignore_ascii_case(name).then(|| v.trim().to_string())
        })
    };
    let Some(origin) = header("origin")
        .filter(|o| o.starts_with("chrome-extension://") || o.starts_with("moz-extension://"))
    else {
        return deny("403 Forbidden");
    };
    if start.starts_with("OPTIONS /tab ") {
        return Reply { status: "204 No Content", origin: Some(origin), tab: None };
    }
    if !start.starts_with("POST /tab ") {
        return deny("404 Not Found");
    }
    match serde_json::from_str::<TabReport>(body).ok().and_then(valid) {
        Some(tab) => Reply { status: "204 No Content", origin: Some(origin), tab: Some(tab) },
        None => Reply { status: "400 Bad Request", origin: Some(origin), tab: None },
    }
}

fn valid(mut t: TabReport) -> Option<TabReport> {
    let host = t.host.trim().to_lowercase();
    let host = host.strip_prefix("www.").unwrap_or(&host).to_string();
    let ok = !host.is_empty()
        && host.len() <= 253
        && host.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-'));
    t.host = host;
    t.title.truncate(t.title.char_indices().nth(1000).map_or(t.title.len(), |(i, _)| i));
    ok.then_some(t)
}

fn read_request(s: &mut TcpStream) -> Option<String> {
    let mut buf = Vec::new();
    let mut chunk = [0u8; 2048];
    loop {
        let n = s.read(&mut chunk).ok()?;
        buf.extend_from_slice(&chunk[..n]);
        let text = String::from_utf8_lossy(&buf);
        if let Some((head, _)) = text.split_once("\r\n\r\n") {
            let want: usize = head
                .lines()
                .find_map(|l| l.to_lowercase().strip_prefix("content-length:")?.trim().parse().ok())
                .unwrap_or(0);
            if buf.len() >= head.len() + 4 + want.min(MAX_REQUEST) {
                return Some(text.into_owned());
            }
        }
        if n == 0 || buf.len() > MAX_REQUEST {
            return None;
        }
    }
}

fn serve(mut s: TcpStream, state: &AppState) {
    let _ = s.set_nonblocking(false);
    let _ = s.set_read_timeout(Some(Duration::from_millis(500)));
    let _ = s.set_write_timeout(Some(Duration::from_millis(500)));
    let Some(req) = read_request(&mut s) else { return };
    let r = handle(&req);
    if r.tab.is_some() {
        state.browser_tab.set(r.tab);
    }
    let cors = r.origin.map_or(String::new(), |o| {
        format!(
            "Access-Control-Allow-Origin: {o}\r\nAccess-Control-Allow-Methods: POST\r\n\
             Access-Control-Allow-Headers: content-type\r\nAccess-Control-Allow-Private-Network: true\r\n"
        )
    });
    let _ = write!(s, "HTTP/1.1 {}\r\n{cors}Content-Length: 0\r\nConnection: close\r\n\r\n", r.status);
}

pub fn start(state: Arc<AppState>) {
    let _ = std::thread::Builder::new().name("pulsedesk-browser".into()).spawn(move || {
        let mut listener: Option<TcpListener> = None;
        loop {
            if !state.settings.read().browser_bridge_enabled {
                listener = None;
                state.browser_tab.set(None);
                std::thread::sleep(Duration::from_secs(2));
                continue;
            }
            if listener.is_none() {
                listener = TcpListener::bind(("127.0.0.1", PORT))
                    .ok()
                    .filter(|l| l.set_nonblocking(true).is_ok());
            }
            match listener.as_ref().map(|l| l.accept()) {
                Some(Ok((s, _))) => serve(s, &state),
                Some(Err(_)) => std::thread::sleep(Duration::from_millis(200)),
                None => std::thread::sleep(Duration::from_secs(5)),
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn post(origin: &str, body: &str) -> Reply {
        handle(&format!("POST /tab HTTP/1.1\r\nHost: 127.0.0.1\r\nOrigin: {origin}\r\n\r\n{body}"))
    }

    #[test]
    fn accepts_extension_and_cleans_host() {
        let r = post("moz-extension://abc", r#"{"host":"WWW.YouTube.com","title":"Film"}"#);
        assert_eq!(r.tab, Some(TabReport { host: "youtube.com".into(), title: "Film".into() }));
    }

    #[test]
    fn rejects_web_pages_and_garbage() {
        assert_eq!(post("https://evil.example", r#"{"host":"a.pl","title":"x"}"#).status, "403 Forbidden");
        assert_eq!(post("chrome-extension://a", r#"{"host":"a b/<","title":"x"}"#).status, "400 Bad Request");
        assert!(handle("GET / HTTP/1.1\r\n\r\n").tab.is_none());
    }

    #[test]
    fn host_is_used_only_for_the_visible_tab() {
        let b = BrowserTab::default();
        b.set(Some(TabReport { host: "a.pl".into(), title: "Strona A".into() }));
        assert_eq!(b.host_for("zen.exe", "Strona A — Zen Browser").as_deref(), Some("a.pl"));
        assert_eq!(b.host_for("zen.exe", "Strona B — Zen Browser"), None);
        assert_eq!(b.host_for("code.exe", "Strona A"), None);
    }
}
