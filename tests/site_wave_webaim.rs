//! Integration tests against the WAVE tool homepage (wave.webaim.org).
//!
//! Site: https://wave.webaim.org/
//!
//! WebAIM's WAVE is itself a well-built accessibility evaluation tool page.
//! We test the tool's own page for accessibility compliance — it should
//! practice what it preaches and be well-structured with proper landmarks,
//! labels, and semantic HTML.

#![cfg(feature = "cdp")]

use ax_browse::protocol::traits::BrowserSession;
use ax_browse::{AriaRole, AxSelector, CdpLauncher, Page, TextMatch};
use chromiumoxide::Browser;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::runtime::Runtime;

const WAVE_URL: &str = "https://wave.webaim.org/";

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

async fn load_page() -> Page {
    let s = ax_browse::new_session(bg_browser(), "about:blank")
        .await
        .expect("new_session");
    s.navigate(WAVE_URL).await.expect("navigate");
    tokio::time::sleep(Duration::from_secs(2)).await;
    Page::new(s)
}

// ---------------------------------------------------------------------------
// Page structure — WAVE should be exemplary
// ---------------------------------------------------------------------------

#[tokio::test]
async fn page_loads() {
    let p = load_page().await;
    let title = p.title().await.unwrap();
    assert!(!title.is_empty(), "WAVE should have a title");
    println!("Title: {title}");
}

#[tokio::test]
async fn has_main_landmark() {
    let p = load_page().await;
    let landmarks = p.landmarks().await.unwrap();
    let has_main = landmarks.iter().any(|n| n.role == AriaRole::Main);
    assert!(has_main, "WAVE should have a main landmark");
}

#[tokio::test]
async fn has_navigation_landmark() {
    let p = load_page().await;
    let landmarks = p.landmarks().await.unwrap();
    let has_nav = landmarks.iter().any(|n| n.role == AriaRole::Navigation);
    assert!(has_nav, "WAVE should have a navigation landmark");
}

#[tokio::test]
async fn all_landmarks() {
    let p = load_page().await;
    let landmarks = p.landmarks().await.unwrap();
    println!("WAVE landmarks: {}", landmarks.len());
    for lm in &landmarks {
        println!("  {:?} {:?}", lm.role, lm.name);
    }
    assert!(landmarks.len() >= 2, "expected at least main + nav");
}

// ---------------------------------------------------------------------------
// Headings
// ---------------------------------------------------------------------------

#[tokio::test]
async fn heading_hierarchy() {
    let p = load_page().await;
    let headings = p.headings().await.unwrap();
    assert!(!headings.is_empty(), "should have headings");
    if let Some(first) = headings.first() {
        let level = first.state.level.unwrap_or(0);
        assert_eq!(level, 1, "first heading should be h1, got h{level}");
    }
    for h in &headings {
        println!("  {:?} level={:?}", h.name, h.state.level);
    }
}

// ---------------------------------------------------------------------------
// URL input form — core feature of the WAVE tool
// ---------------------------------------------------------------------------

#[tokio::test]
async fn has_url_input() {
    let p = load_page().await;
    let inputs = p.find(AxSelector::role(AriaRole::TextBox)).await.unwrap();
    assert!(!inputs.matches.is_empty(), "WAVE should have a URL input field");
    let labeled: Vec<_> = inputs.matches.iter()
        .filter(|n| n.name.is_some() && !n.name.as_ref().unwrap().trim().is_empty())
        .collect();
    assert_eq!(
        labeled.len(), inputs.matches.len(),
        "all inputs should be labeled"
    );
}

#[tokio::test]
async fn has_submit_button() {
    let p = load_page().await;
    let buttons = p.find(AxSelector::role(AriaRole::Button)).await.unwrap();
    assert!(!buttons.matches.is_empty(), "should have at least one button");
    for b in &buttons.matches {
        println!("  button: {:?}", b.name);
    }
}

// ---------------------------------------------------------------------------
// Links
// ---------------------------------------------------------------------------

#[tokio::test]
async fn links_have_names() {
    let p = load_page().await;
    let links = p.find(AxSelector::role(AriaRole::Link)).await.unwrap();
    let unnamed: Vec<_> = links.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    assert!(
        unnamed.is_empty(),
        "WAVE page should have all links named, {} unnamed",
        unnamed.len()
    );
}

// ---------------------------------------------------------------------------
// Images
// ---------------------------------------------------------------------------

#[tokio::test]
async fn images_have_alt() {
    let p = load_page().await;
    let images = p.find(AxSelector::role(AriaRole::Image)).await.unwrap();
    if images.matches.is_empty() {
        println!("No images found");
        return;
    }
    let missing: Vec<_> = images.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    assert!(
        missing.is_empty(),
        "all images should have alt, {} missing",
        missing.len()
    );
}

// ---------------------------------------------------------------------------
// Snapshot
// ---------------------------------------------------------------------------

#[tokio::test]
async fn snapshot_non_trivial() {
    let p = load_page().await;
    let tree = p.snapshot().await.unwrap();
    let count = tree.iter().count();
    println!("WAVE page: {count} AX tree nodes");
    assert!(count > 20, "expected substantial tree for WAVE tool page");
}
