//! Integration tests against a real headless Chromium browser.
//!
//! Requires the `cdp` feature and a working Chromium binary.
//! Set `CHROMIUM_PATH` or ensure `chromium` is on PATH.

#![cfg(feature = "cdp")]

use ax_browse::protocol::traits::BrowserSession;
use ax_browse::{AriaRole, CdpLauncher};
use chromiumoxide::Browser;
use std::sync::OnceLock;
use tokio::runtime::Runtime;

// Dedicated long-lived background runtime that drives the browser handler.
// This ensures the handler task is NOT tied to any individual test's runtime.
struct BgBrowser {
    browser: Browser,
    // Keep the runtime alive so the handler task inside it keeps running.
    _rt: Runtime,
}

// SAFETY: Browser uses futures::channel internally (runtime-agnostic channels).
// new_page(&self) clones the sender and is safe to call concurrently.
unsafe impl Sync for BgBrowser {}

static BG: OnceLock<BgBrowser> = OnceLock::new();

fn bg_browser() -> &'static Browser {
    &BG.get_or_init(|| {
        // OnceLock::get_or_init is synchronous and may be called from within a #[tokio::test]
        // runtime. Calling block_on from within an existing runtime panics, so we initialize
        // the background runtime on a dedicated std thread outside any runtime context.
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

async fn session() -> ax_browse::CdpSession {
    ax_browse::new_session(bg_browser(), "about:blank").await.expect("new_session")
}

#[tokio::test]
async fn test_navigate_and_title() {
    let s = session().await;
    s.navigate("data:text/html,<title>Hello CDP</title><h1>Hi</h1>").await.unwrap();
    let title = s.title().await.unwrap();
    assert_eq!(title, "Hello CDP");
    let url = s.url().await.unwrap();
    assert!(url.starts_with("data:"), "unexpected url: {url}");
}

#[tokio::test]
async fn test_get_ax_tree_roles() {
    let s = session().await;
    s.navigate("data:text/html,<button>Click me</button>").await.unwrap();
    let tree = s.accessibility().get_tree().await.unwrap();
    let roles: Vec<&AriaRole> = tree.iter().map(|n| &n.role).collect();
    assert!(roles.contains(&&AriaRole::Button), "expected Button in: {roles:?}");
}

#[tokio::test]
async fn test_query_tree_by_role() {
    let s = session().await;
    s.navigate("data:text/html,<button>Save</button><button>Cancel</button>").await.unwrap();
    let buttons = s.accessibility().query_tree(None, Some("button")).await.unwrap();
    assert_eq!(buttons.len(), 2, "expected 2 buttons, got {}", buttons.len());
}

#[tokio::test]
async fn test_query_tree_by_name() {
    let s = session().await;
    s.navigate("data:text/html,<button>Submit form</button>").await.unwrap();
    let nodes = s.accessibility().query_tree(Some("Submit"), None).await.unwrap();
    assert!(!nodes.is_empty(), "expected node with name containing 'Submit'");
}

#[tokio::test]
async fn test_dom_query_selector() {
    let s = session().await;
    s.navigate("data:text/html,<div class='item'>A</div><div class='item'>B</div>")
        .await
        .unwrap();
    let nodes = s.dom().query_selector(".item").await.unwrap();
    assert_eq!(nodes.len(), 2, "expected 2 .item elements");
}

#[tokio::test]
async fn test_dom_outer_html() {
    let s = session().await;
    s.navigate("data:text/html,<p id='p1'>Hello</p>").await.unwrap();
    let nodes = s.dom().query_selector("#p1").await.unwrap();
    assert_eq!(nodes.len(), 1);
    let html = s.dom().outer_html(nodes[0]).await.unwrap();
    assert!(html.contains("Hello"), "outer_html: {html}");
}

#[tokio::test]
async fn test_dom_text_content() {
    let s = session().await;
    s.navigate("data:text/html,<span id='s1'>world</span>").await.unwrap();
    let nodes = s.dom().query_selector("#s1").await.unwrap();
    let text = s.dom().text_content(nodes[0]).await.unwrap();
    assert_eq!(text, "world");
}

#[tokio::test]
async fn test_dom_bounding_box() {
    let s = session().await;
    s.navigate(
        "data:text/html,<div style='width:100px;height:50px;position:absolute;top:10px;left:20px'>box</div>",
    )
    .await
    .unwrap();
    let nodes = s.dom().query_selector("div").await.unwrap();
    let rect = s.dom().bounding_box(nodes[0]).await.unwrap();
    assert!(rect.is_some(), "expected a bounding box");
    let r = rect.unwrap();
    assert!(r.width > 0.0, "width should be positive");
    assert!(r.height > 0.0, "height should be positive");
}

#[tokio::test]
async fn test_evaluate_js() {
    let s = session().await;
    let val = s.evaluate("1 + 2").await.unwrap();
    assert_eq!(val, serde_json::json!(3));
}

#[tokio::test]
async fn test_find_by_text_exact() {
    let s = session().await;
    s.navigate("data:text/html,<p>Exact Match</p><p>Exact Match Extra</p>")
        .await
        .unwrap();
    let exact = s.dom().find_by_text("Exact Match", true).await.unwrap();
    assert_eq!(exact.len(), 1, "exact match should find 1 node");
    let contains = s.dom().find_by_text("Exact Match", false).await.unwrap();
    assert_eq!(contains.len(), 2, "contains match should find 2 nodes");
}
