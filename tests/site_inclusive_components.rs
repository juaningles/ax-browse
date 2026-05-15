//! Integration tests against Inclusive Components (inclusive-components.design).
//!
//! Site: https://inclusive-components.design/
//!
//! A pattern library of accessible UI components by Heydon Pickering.
//! Represents best-practice implementations — expected to produce very few
//! or zero accessibility violations. Useful as a false-positive control
//! to confirm the scanner does not flag well-authored markup.

#![cfg(feature = "cdp")]

use ax_browse::protocol::traits::BrowserSession;
use ax_browse::{AriaRole, AxSelector, CdpLauncher, Page, TextMatch};
use chromiumoxide::Browser;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::runtime::Runtime;

const BASE_URL: &str = "https://inclusive-components.design/";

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
// Homepage — baseline for a well-authored site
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
    assert!(!landmarks.is_empty(), "well-authored site should expose landmarks");
    let has_main = landmarks.iter().any(|n| n.role == AriaRole::Main);
    assert!(has_main, "should have a main landmark");
    for lm in &landmarks {
        println!("  {:?} {:?}", lm.role, lm.name);
    }
}

#[tokio::test]
async fn homepage_has_heading_hierarchy() {
    let p = load_page("").await;
    let headings = p.headings().await.unwrap();
    assert!(!headings.is_empty(), "should have headings");
    if let Some(first) = headings.first() {
        let level = first.state.level.unwrap_or(0);
        assert_eq!(level, 1, "first heading should be h1, got h{level}");
    }
}

// ---------------------------------------------------------------------------
// Links and navigation — no ambiguous names expected
// ---------------------------------------------------------------------------

#[tokio::test]
async fn all_links_have_names() {
    let p = load_page("").await;
    let links = p.find(AxSelector::role(AriaRole::Link)).await.unwrap();
    assert!(!links.matches.is_empty(), "page should have links");
    let unnamed: Vec<_> = links.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    assert!(
        unnamed.is_empty(),
        "all links should have accessible names on a best-practice site, {} unnamed",
        unnamed.len()
    );
}

#[tokio::test]
async fn navigation_landmark_present() {
    let p = load_page("").await;
    let landmarks = p.landmarks().await.unwrap();
    let has_nav = landmarks.iter().any(|n| n.role == AriaRole::Navigation);
    assert!(has_nav, "should have a navigation landmark");
}

// ---------------------------------------------------------------------------
// Images — proper alt text expected
// ---------------------------------------------------------------------------

#[tokio::test]
async fn images_have_alt_text() {
    let p = load_page("").await;
    let images = p.find(AxSelector::role(AriaRole::Image)).await.unwrap();
    if images.matches.is_empty() {
        println!("No images found on homepage");
        return;
    }
    let missing: Vec<_> = images.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    assert!(
        missing.is_empty(),
        "all images should have alt text, {} missing",
        missing.len()
    );
}

// ---------------------------------------------------------------------------
// Component detail pages
// ---------------------------------------------------------------------------

#[tokio::test]
async fn tabbed_interfaces_page_loads() {
    let p = load_page("tabbed-interfaces/").await;
    let title = p.title().await.unwrap();
    assert!(!title.is_empty());
    let tree = p.snapshot().await.unwrap();
    let count = tree.iter().count();
    println!("Tabbed interfaces page: {count} AX nodes");
    assert!(count > 10, "expected substantial tree");
}

#[tokio::test]
async fn toggle_buttons_page_loads() {
    let p = load_page("toggle-button/").await;
    let headings = p.headings().await.unwrap();
    assert!(!headings.is_empty(), "component page should have headings");
}

#[tokio::test]
async fn tooltips_page_loads() {
    let p = load_page("tooltips-toggletips/").await;
    let landmarks = p.landmarks().await.unwrap();
    assert!(!landmarks.is_empty(), "component page should have landmarks");
}

// ---------------------------------------------------------------------------
// Snapshot
// ---------------------------------------------------------------------------

#[tokio::test]
async fn formatted_snapshot_clean() {
    let p = load_page("").await;
    let formatted = p.snapshot_formatted().await.unwrap();
    assert!(!formatted.is_empty());
    let line_count = formatted.lines().count();
    println!("Formatted snapshot: {line_count} lines");
}
