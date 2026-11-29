//! Links in the terminal open in the user's browser, never in ChamTerm's webview.
//!
//! ChamTerm itself fetches nothing: it hands the address to the operating system, which starts the default browser.
//! Only `http` and `https` addresses are opened, so a program cannot make a click start some other protocol's handler.

use tauri::Runtime;
use tauri::Url;
use tauri::plugin::{Builder, TauriPlugin};

/// Whether `url` may be opened in the browser: `http` or `https`, with a host, and nothing that could be read as
/// more than one argument.
fn may_open(url: &str) -> bool {
    let Ok(parsed) = Url::parse(url) else {
        return false;
    };
    matches!(parsed.scheme(), "http" | "https")
        && parsed.host_str().is_some_and(|h| !h.is_empty())
        && !url.chars().any(|c| c.is_whitespace() || c.is_control())
}

/// Opens `url` in the default browser. The webview calls it on a Ctrl+click (Cmd+click on macOS) of a link.
#[tauri::command]
pub fn open_link(url: String) -> Result<(), String> {
    if !may_open(&url) {
        return Err(format!(
            "ChamTerm opens only http and https links, not {url:?}"
        ));
    }
    crate::platform::open_in_browser(&url).map_err(|e| format!("opening {url}: {e}"))
}

/// Whether the webview may show `url`: only ChamTerm's own pages. Anything else, a link included, would replace the
/// terminal and break its calls to the host.
fn is_app_page(url: &Url) -> bool {
    match (url.scheme(), url.host_str()) {
        ("tauri", Some("localhost")) => true,
        ("http" | "https", Some("tauri.localhost")) => true,
        ("http", Some("localhost")) => cfg!(debug_assertions) && url.port() == Some(1420),
        _ => false,
    }
}

/// Keeps the webview on ChamTerm's own pages.
pub fn navigation_guard<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("navigation-guard")
        .on_navigation(|_, url| is_app_page(url))
        .build()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn web_links_may_be_opened() {
        assert!(may_open("https://code.claude.com/docs"));
        assert!(may_open("http://example.com/a?b=c&d=e#f"));
    }

    #[test]
    fn other_links_may_not() {
        for url in [
            "file:///C:/Windows/System32/calc.exe",
            "file://server/share/setup.exe",
            "ftp://example.com/file",
            "ssh://example.com",
            "ms-settings:privacy",
            "javascript:alert(1)",
            "https://",
            "not a link",
            "https://example.com/a b",
            "https://example.com/\n--flag",
        ] {
            assert!(!may_open(url), "{url:?} was allowed");
        }
    }

    #[test]
    fn the_webview_stays_on_chamterms_pages() {
        let page = |u: &str| is_app_page(&Url::parse(u).unwrap());
        assert!(page("tauri://localhost/index.html"));
        assert!(page("http://tauri.localhost/"));
        assert_eq!(page("http://localhost:1420/"), cfg!(debug_assertions));
        assert!(!page("http://localhost:8080/"));
        assert!(!page("https://code.claude.com/docs"));
        assert!(!page("https://tauri.localhost.example.com/"));
    }
}
