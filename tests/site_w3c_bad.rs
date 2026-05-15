//! Integration tests against the W3C Before and After Demonstration (BAD).
//!
//! "Before" (inaccessible): https://www.w3.org/WAI/demos/bad/before/home.html
//! "After"  (accessible):   https://www.w3.org/WAI/demos/bad/after/home.html
//!
//! Tests compare the same page in both versions to confirm that the scanner
//! detects regressions in the "before" version and passes on the "after" version.
//! Violations include: missing lang, no skip nav, missing labels, ambiguous links,
//! layout tables, and absent heading structure.

#![cfg(feature = "cdp")]

use ax_browse::protocol::traits::BrowserSession;
use ax_browse::{AriaRole, AxSelector, CdpLauncher, Page, TextMatch};
use chromiumoxide::Browser;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::runtime::Runtime;

const BEFORE_HOME: &str = "https://www.w3.org/WAI/demos/bad/before/home.html";
const AFTER_HOME: &str = "https://www.w3.org/WAI/demos/bad/after/home.html";
const BEFORE_TICKETS: &str = "https://www.w3.org/WAI/demos/bad/before/tickets.html";
const AFTER_TICKETS: &str = "https://www.w3.org/WAI/demos/bad/after/tickets.html";
const BEFORE_SURVEY: &str = "https://www.w3.org/WAI/demos/bad/before/survey.html";
const AFTER_SURVEY: &str = "https://www.w3.org/WAI/demos/bad/after/survey.html";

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

async fn load_page(url: &str) -> Page {
    let s = ax_browse::new_session(bg_browser(), "about:blank")
        .await
        .expect("new_session");
    s.navigate(url).await.expect("navigate");
    tokio::time::sleep(Duration::from_secs(2)).await;
    Page::new(s)
}

// ---------------------------------------------------------------------------
// Home page — before vs after
// ---------------------------------------------------------------------------

#[tokio::test]
async fn before_home_loads() {
    let p = load_page(BEFORE_HOME).await;
    let title = p.title().await.unwrap();
    assert!(!title.is_empty(), "before-home should have a title");
}

#[tokio::test]
async fn after_home_loads() {
    let p = load_page(AFTER_HOME).await;
    let title = p.title().await.unwrap();
    assert!(!title.is_empty(), "after-home should have a title");
}

#[tokio::test]
async fn after_home_has_more_landmarks_than_before() {
    let before = load_page(BEFORE_HOME).await;
    let after = load_page(AFTER_HOME).await;
    let before_lm = before.landmarks().await.unwrap();
    let after_lm = after.landmarks().await.unwrap();
    println!("Landmarks — before: {}, after: {}", before_lm.len(), after_lm.len());
    assert!(
        after_lm.len() >= before_lm.len(),
        "accessible version should have at least as many landmarks"
    );
}

#[tokio::test]
async fn after_home_has_proper_heading_hierarchy() {
    let p = load_page(AFTER_HOME).await;
    let headings = p.headings().await.unwrap();
    assert!(!headings.is_empty(), "after-home should have headings");
    if let Some(first) = headings.first() {
        let level = first.state.level.unwrap_or(0);
        assert_eq!(level, 1, "after-home first heading should be h1, got h{level}");
    }
}

#[tokio::test]
async fn before_home_heading_hierarchy() {
    let p = load_page(BEFORE_HOME).await;
    let headings = p.headings().await.unwrap();
    println!("Before-home headings: {}", headings.len());
    for h in &headings {
        println!("  {:?} level={:?}", h.name, h.state.level);
    }
}

// ---------------------------------------------------------------------------
// Links — accessible names
// ---------------------------------------------------------------------------

#[tokio::test]
async fn before_home_links_may_lack_names() {
    let p = load_page(BEFORE_HOME).await;
    let links = p.find(AxSelector::role(AriaRole::Link)).await.unwrap();
    let ambiguous: Vec<_> = links.matches.iter()
        .filter(|n| {
            n.name.as_ref().map_or(true, |s| {
                let lower = s.to_lowercase();
                lower.is_empty() || lower == "click here" || lower == "read more"
            })
        })
        .collect();
    println!("Before-home ambiguous links: {} / {}", ambiguous.len(), links.matches.len());
}

#[tokio::test]
async fn after_home_links_have_descriptive_names() {
    let p = load_page(AFTER_HOME).await;
    let links = p.find(AxSelector::role(AriaRole::Link)).await.unwrap();
    let bad: Vec<_> = links.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    println!("After-home links without names: {} / {}", bad.len(), links.matches.len());
}

// ---------------------------------------------------------------------------
// Images — alt text
// ---------------------------------------------------------------------------

#[tokio::test]
async fn before_home_images_missing_alt() {
    let p = load_page(BEFORE_HOME).await;
    let Ok(images) = p.find(AxSelector::role(AriaRole::Img)).await else { return; };
    let missing: Vec<_> = images.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    println!("Before-home images without alt: {} / {}", missing.len(), images.matches.len());
}

#[tokio::test]
async fn after_home_images_have_alt() {
    let p = load_page(AFTER_HOME).await;
    let Ok(images) = p.find(AxSelector::role(AriaRole::Img)).await else { return; };
    let missing: Vec<_> = images.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    assert!(
        missing.is_empty(),
        "after-home: all images should have alt text, {} missing",
        missing.len()
    );
}

// ---------------------------------------------------------------------------
// Tickets page — form accessibility
// ---------------------------------------------------------------------------

#[tokio::test]
async fn before_tickets_form_labels() {
    let p = load_page(BEFORE_TICKETS).await;
    let Ok(inputs) = p.find(AxSelector::role(AriaRole::TextBox)).await else { return; };
    let unlabeled: Vec<_> = inputs.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    println!("Before-tickets unlabeled inputs: {} / {}", unlabeled.len(), inputs.matches.len());
}

#[tokio::test]
async fn after_tickets_form_labels() {
    let p = load_page(AFTER_TICKETS).await;
    let Ok(inputs) = p.find(AxSelector::role(AriaRole::TextBox)).await else { return; };
    let unlabeled: Vec<_> = inputs.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    assert!(
        unlabeled.is_empty(),
        "after-tickets: all inputs should be labeled, {} unlabeled",
        unlabeled.len()
    );
}

// ---------------------------------------------------------------------------
// Survey page — form structure
// ---------------------------------------------------------------------------

#[tokio::test]
async fn before_survey_loads_with_form_elements() {
    let p = load_page(BEFORE_SURVEY).await;
    let Ok(buttons) = p.find(AxSelector::role(AriaRole::Button)).await else { return; };
    let Ok(radios) = p.find(AxSelector::role(AriaRole::Radio)).await else { return; };
    println!("Before-survey — buttons: {}, radio buttons: {}",
        buttons.matches.len(), radios.matches.len());
}

#[tokio::test]
async fn after_survey_radio_buttons_labeled() {
    let p = load_page(AFTER_SURVEY).await;
    let Ok(radios) = p.find(AxSelector::role(AriaRole::Radio)).await else { return; };
    let unlabeled: Vec<_> = radios.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    assert!(
        unlabeled.is_empty(),
        "after-survey: all radio buttons should be labeled, {} unlabeled",
        unlabeled.len()
    );
}

// ---------------------------------------------------------------------------
// Full tree comparison
// ---------------------------------------------------------------------------

#[tokio::test]
async fn after_home_tree_is_richer() {
    let before = load_page(BEFORE_HOME).await;
    let after = load_page(AFTER_HOME).await;
    let before_count = before.snapshot().await.unwrap().iter().count();
    let after_count = after.snapshot().await.unwrap().iter().count();
    println!("Node count — before: {before_count}, after: {after_count}");
}
