//! Integration tests against HTML5 Accessibility (html5accessibility.com).
//!
//! Site: https://html5accessibility.com/
//!
//! Tracks which HTML5 features have accessible browser support.
//! Each feature has its own test page. Useful for verifying that ARIA roles,
//! semantic elements, and HTML5 input types expose correct accessibility tree info.
//! This is a compliant site — expect few or zero violations.

#![cfg(feature = "cdp")]

use ax_browse::protocol::traits::BrowserSession;
use ax_browse::{AriaRole, AxSelector, CdpLauncher, Page, TextMatch};
use chromiumoxide::Browser;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::runtime::Runtime;

const BASE_URL: &str = "https://html5accessibility.com/";

struct BgBrowser {
    browser: Browser,
    _rt: Runtime,
}
unsafe impl Sync for BgBrowser {}

static BG: OnceLock<BgBrowser> = OnceLock::new();

fn bg_browser() -> &'static Browser {
    &BG.get_or_init(|| {
        std::thread::spawn(|| {
            let rt = tokio::runtime::Builder::new_multi_thread()
                .enable_all()
                .build()
                .expect("bg runtime");
            let browser = rt.block_on(async {
                let (browser, _handle) =
                    CdpLauncher::new().launch().await.expect("browser launch");
                browser
            });
            BgBrowser { browser, _rt: rt }
        })
        .join()
        .expect("browser init thread panicked")
    })
    .browser
}

async fn load_page(path: &str) -> Page {
    let s = ax_browse::new_session(bg_browser(), "about:blank")
        .await
        .expect("new_session");
    let url = format!("{BASE_URL}{path}");
    s.navigate(&url).await.expect("navigate");
    tokio::time::sleep(Duration::from_secs(2)).await;
    Page::new(s)
}

// ---------------------------------------------------------------------------
// Homepage structure
// ---------------------------------------------------------------------------

#[tokio::test]
async fn homepage_loads() {
    let p = load_page("").await;
    let title = p.title().await.unwrap();
    assert!(!title.is_empty(), "homepage should have a title");
    println!("Title: {title}");
}

#[tokio::test]
async fn homepage_has_landmarks() {
    let p = load_page("").await;
    let landmarks = p.landmarks().await.unwrap();
    assert!(!landmarks.is_empty(), "compliant site should expose landmarks");
    for lm in &landmarks {
        println!("  {:?} {:?}", lm.role, lm.name);
    }
}

#[tokio::test]
async fn homepage_has_headings() {
    let p = load_page("").await;
    let headings = p.headings().await.unwrap();
    assert!(!headings.is_empty(), "homepage should have headings");
    for h in &headings {
        println!("  {:?} level={:?}", h.name, h.state.level);
    }
}

#[tokio::test]
async fn homepage_heading_starts_at_h1() {
    let p = load_page("").await;
    let headings = p.headings().await.unwrap();
    if let Some(first) = headings.first() {
        let level = first.state.level.unwrap_or(0);
        assert_eq!(level, 1, "first heading should be h1, got h{level}");
    }
}

// ---------------------------------------------------------------------------
// Links should be well-labeled on a compliant site
// ---------------------------------------------------------------------------

#[tokio::test]
async fn links_have_accessible_names() {
    let p = load_page("").await;
    let links = p.find(AxSelector::role(AriaRole::Link)).await.unwrap();
    assert!(!links.matches.is_empty(), "page should have links");
    let unnamed: Vec<_> = links.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    assert!(
        unnamed.is_empty(),
        "all links should have accessible names, {} unnamed",
        unnamed.len()
    );
}

// ---------------------------------------------------------------------------
// Semantic elements
// ---------------------------------------------------------------------------

#[tokio::test]
async fn tree_contains_semantic_roles() {
    let p = load_page("").await;
    let tree = p.snapshot().await.unwrap();
    let roles: Vec<_> = tree.iter().map(|n| &n.role).collect();
    let has_nav = roles.contains(&&AriaRole::Navigation);
    let has_main = roles.contains(&&AriaRole::Main);
    println!("Semantic roles — navigation: {has_nav}, main: {has_main}");
}

#[tokio::test]
async fn snapshot_node_count() {
    let p = load_page("").await;
    let tree = p.snapshot().await.unwrap();
    let count = tree.iter().count();
    println!("Total AX tree nodes: {count}");
    assert!(count > 5, "expected non-trivial tree, got {count} nodes");
}

// ---------------------------------------------------------------------------
// Formatted snapshot for human review
// ---------------------------------------------------------------------------

#[tokio::test]
async fn formatted_snapshot_readable() {
    let p = load_page("").await;
    let formatted = p.snapshot_formatted().await.unwrap();
    assert!(!formatted.is_empty(), "formatted snapshot should not be empty");
    let line_count = formatted.lines().count();
    println!("Formatted snapshot: {line_count} lines");
}
