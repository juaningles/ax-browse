//! Integration tests against the Deque MarsCommuter accessibility demo.
//!
//! Site: https://dequeuniversity.com/demo/mars/
//! Known issues documented at: https://dequeuniversity.com/demo/mars/notes
//!
//! This site is purpose-built by Deque to test accessibility scanners.
//! Expect WCAG 2.1 A/AA violations: missing labels, low contrast,
//! absent alt text, keyboard traps, and missing ARIA landmarks.

#![cfg(feature = "cdp")]

use ax_browse::protocol::traits::BrowserSession;
use ax_browse::{AriaRole, AxSelector, CdpLauncher, Page, TextMatch};
use chromiumoxide::Browser;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::runtime::Runtime;

const BASE_URL: &str = "https://dequeuniversity.com/demo/mars/";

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

async fn page(path: &str) -> Page {
    let s = ax_browse::new_session(bg_browser(), "about:blank")
        .await
        .expect("new_session");
    let url = format!("{BASE_URL}{path}");
    s.navigate(&url).await.expect("navigate");
    tokio::time::sleep(Duration::from_secs(2)).await;
    Page::new(s)
}

// ---------------------------------------------------------------------------
// Page loading & structure
// ---------------------------------------------------------------------------

#[tokio::test]
async fn loads_homepage() {
    let p = page("").await;
    let title = p.title().await.unwrap();
    assert!(!title.is_empty(), "page should have a title");
}

#[tokio::test]
async fn snapshot_is_non_trivial() {
    let p = page("").await;
    let tree = p.snapshot().await.unwrap();
    let node_count = tree.iter().count();
    assert!(node_count > 10, "expected a complex tree, got {node_count} nodes");
}

#[tokio::test]
async fn formatted_snapshot_contains_roles() {
    let p = page("").await;
    let formatted = p.snapshot_formatted().await.unwrap();
    assert!(formatted.contains("[link]") || formatted.contains("[button]"),
        "formatted snapshot should contain interactive roles");
}

// ---------------------------------------------------------------------------
// Landmark & heading structure
// ---------------------------------------------------------------------------

#[tokio::test]
async fn has_landmarks() {
    let p = page("").await;
    let landmarks = p.landmarks().await.unwrap();
    // MarsCommuter may be missing some landmarks — record what we find.
    println!("Landmarks found: {}", landmarks.len());
    for lm in &landmarks {
        println!("  {:?} {:?}", lm.role, lm.name);
    }
}

#[tokio::test]
async fn has_headings() {
    let p = page("").await;
    let headings = p.headings().await.unwrap();
    assert!(!headings.is_empty(), "page should have at least one heading");
    for h in &headings {
        println!("  heading: {:?} level={:?}", h.name, h.state.level);
    }
}

#[tokio::test]
async fn heading_hierarchy_starts_at_h1() {
    let p = page("").await;
    let headings = p.headings().await.unwrap();
    if let Some(first) = headings.first() {
        let level = first.state.level.unwrap_or(0);
        assert_eq!(level, 1, "first heading should be h1, got h{level}");
    }
}

// ---------------------------------------------------------------------------
// Navigation & links
// ---------------------------------------------------------------------------

#[tokio::test]
async fn find_links() {
    let p = page("").await;
    let result = p.find(AxSelector::role(AriaRole::Link)).await.unwrap();
    assert!(!result.matches.is_empty(), "page should contain links");
    println!("Found {} links", result.matches.len());
}

#[tokio::test]
async fn links_have_accessible_names() {
    let p = page("").await;
    let result = p.find(AxSelector::role(AriaRole::Link)).await.unwrap();
    let unnamed: Vec<_> = result.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    // MarsCommuter is expected to have some unnamed links as an intentional violation.
    println!("Links without accessible names: {} / {}", unnamed.len(), result.matches.len());
}

// ---------------------------------------------------------------------------
// Images
// ---------------------------------------------------------------------------

#[tokio::test]
async fn find_images() {
    let p = page("").await;
    let result = p.find(AxSelector::role(AriaRole::Image)).await.unwrap();
    println!("Found {} images", result.matches.len());
    let missing_alt: Vec<_> = result.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    // Known violation: missing alt text on some images.
    println!("Images missing alt text: {} / {}", missing_alt.len(), result.matches.len());
}

// ---------------------------------------------------------------------------
// Forms
// ---------------------------------------------------------------------------

#[tokio::test]
async fn find_form_inputs() {
    let p = page("").await;
    let textboxes = p.find(AxSelector::role(AriaRole::TextBox)).await.unwrap();
    let comboboxes = p.find(AxSelector::role(AriaRole::ComboBox)).await.unwrap();
    let total = textboxes.matches.len() + comboboxes.matches.len();
    println!("Form inputs found: {total} (textbox={}, combobox={})",
        textboxes.matches.len(), comboboxes.matches.len());
}

#[tokio::test]
async fn form_inputs_have_labels() {
    let p = page("").await;
    let textboxes = p.find(AxSelector::role(AriaRole::TextBox)).await.unwrap();
    let unlabeled: Vec<_> = textboxes.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    // Known violation: some form inputs may lack labels.
    println!("Unlabeled text inputs: {} / {}", unlabeled.len(), textboxes.matches.len());
}

// ---------------------------------------------------------------------------
// Buttons
// ---------------------------------------------------------------------------

#[tokio::test]
async fn find_buttons() {
    let p = page("").await;
    let result = p.find(AxSelector::role(AriaRole::Button)).await.unwrap();
    assert!(!result.matches.is_empty(), "page should contain buttons");
    for b in &result.matches {
        println!("  button: {:?}", b.name);
    }
}
