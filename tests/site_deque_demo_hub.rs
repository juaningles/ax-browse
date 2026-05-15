//! Integration tests against the Deque University Demo Hub.
//!
//! Site: https://dequeuniversity.com/demo/
//!
//! Collection of demo apps (Awesome Recipes, Dream Destination, etc.)
//! each targeting different real-world patterns with intentional
//! accessibility violations. Good for regression testing across page types.

#![cfg(feature = "cdp")]

use ax_browse::protocol::traits::BrowserSession;
use ax_browse::{AriaRole, AxSelector, CdpLauncher, Page, TextMatch};
use chromiumoxide::Browser;
use std::sync::OnceLock;
use std::time::Duration;
use tokio::runtime::Runtime;

const DEMO_HUB: &str = "https://dequeuniversity.com/demo/";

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
// Demo hub index
// ---------------------------------------------------------------------------

#[tokio::test]
async fn hub_page_loads() {
    let p = load_page(DEMO_HUB).await;
    let title = p.title().await.unwrap();
    assert!(!title.is_empty(), "demo hub should have a title");
    println!("Title: {title}");
}

#[tokio::test]
async fn hub_page_has_links_to_demos() {
    let p = load_page(DEMO_HUB).await;
    let links = p.find(AxSelector::role(AriaRole::Link)).await.unwrap();
    assert!(!links.matches.is_empty(), "hub should link to demo apps");
    println!("Demo links found: {}", links.matches.len());
    for link in &links.matches {
        println!("  {:?}", link.name);
    }
}

#[tokio::test]
async fn hub_page_headings() {
    let p = load_page(DEMO_HUB).await;
    let headings = p.headings().await.unwrap();
    println!("Hub headings: {}", headings.len());
    for h in &headings {
        println!("  {:?} level={:?}", h.name, h.state.level);
    }
}

// ---------------------------------------------------------------------------
// Awesome Recipes demo (if available at sub-path)
// ---------------------------------------------------------------------------

#[tokio::test]
async fn recipes_demo_loads() {
    let p = load_page("https://dequeuniversity.com/demo/dream/").await;
    let title = p.title().await.unwrap();
    println!("Dream Destination title: {title}");
    let tree = p.snapshot().await.unwrap();
    let count = tree.iter().count();
    println!("AX tree node count: {count}");
}

#[tokio::test]
async fn recipes_demo_landmarks() {
    let p = load_page("https://dequeuniversity.com/demo/dream/").await;
    let landmarks = p.landmarks().await.unwrap();
    println!("Dream Destination landmarks: {}", landmarks.len());
    for lm in &landmarks {
        println!("  {:?} {:?}", lm.role, lm.name);
    }
}

#[tokio::test]
async fn recipes_demo_images() {
    let p = load_page("https://dequeuniversity.com/demo/dream/").await;
    let images = p.find(AxSelector::role(AriaRole::Image)).await.unwrap();
    let missing_alt: Vec<_> = images.matches.iter()
        .filter(|n| n.name.as_ref().map_or(true, |s| s.trim().is_empty()))
        .collect();
    println!("Images: {} total, {} missing alt", images.matches.len(), missing_alt.len());
}

// ---------------------------------------------------------------------------
// Cross-demo comparison
// ---------------------------------------------------------------------------

#[tokio::test]
async fn hub_snapshot_summary() {
    let p = load_page(DEMO_HUB).await;
    let formatted = p.snapshot_formatted().await.unwrap();
    let line_count = formatted.lines().count();
    println!("Hub formatted snapshot: {line_count} lines");
    assert!(line_count > 5, "hub page should have non-trivial snapshot");
}
