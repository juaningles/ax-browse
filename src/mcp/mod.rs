mod tools;

use std::borrow::Cow;
use std::sync::Arc;

use chromiumoxide::Browser;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::error::WebAxError;
use crate::model::node::AxNode;
use crate::model::role::AriaRole;
use crate::model::selector::{AxSelector, TextMatch};
use crate::strategy::resolve::ResolveResult;
use crate::{CdpLauncher, Page};

pub use tools::*;

pub type McpError = rmcp::Error;

pub struct AxBrowseMcp {
    browser: Arc<Browser>,
    _browser_handle: JoinHandle<()>,
    pub(crate) page: Arc<Mutex<Option<Page>>>,
}

impl AxBrowseMcp {
    pub async fn new(chromium_path: Option<String>) -> Result<Self, WebAxError> {
        let launcher = match chromium_path {
            Some(path) => CdpLauncher::with_executable(path),
            None => CdpLauncher::new(),
        };
        let (browser, handle) = launcher.launch().await?;
        Ok(Self {
            browser: Arc::new(browser),
            _browser_handle: handle,
            page: Arc::new(Mutex::new(None)),
        })
    }

    pub(crate) async fn ensure_page(&self) -> Result<(), McpError> {
        let mut guard = self.page.lock().await;
        if guard.is_none() {
            let session = crate::protocol::cdp::new_session(&self.browser, "about:blank")
                .await
                .map_err(to_mcp_error)?;
            *guard = Some(Page::new(session));
        }
        Ok(())
    }
}

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

pub(crate) fn to_mcp_error(e: WebAxError) -> McpError {
    let code = match &e {
        WebAxError::NoMatch { .. } => -32001,
        WebAxError::AmbiguousMatch { .. } => -32002,
        WebAxError::NotInteractable { .. } => -32003,
        WebAxError::Timeout { .. } => -32004,
        _ => -32603,
    };
    rmcp::Error::new(rmcp::model::ErrorCode(code), Cow::from(e.to_string()), None)
}

pub(crate) fn build_selector(
    role: Option<&str>,
    name: Option<&str>,
    name_match: Option<&str>,
    css: Option<&str>,
) -> Result<AxSelector, McpError> {
    let mut sel = AxSelector::default();
    if let Some(r) = role {
        sel = sel.with_role(AriaRole::from_str_role(r));
    }
    if let Some(n) = name {
        let tm = match name_match.unwrap_or("contains") {
            "exact" => TextMatch::Exact(n.into()),
            "contains" => TextMatch::Contains(n.into()),
            "regex" => TextMatch::Regex(n.into()),
            other => {
                return Err(rmcp::Error::new(
                    rmcp::model::ErrorCode(-32602),
                    Cow::from(format!(
                        "invalid name_match: {other} (use exact, contains, or regex)"
                    )),
                    None,
                ));
            }
        };
        sel = sel.with_name(tm);
    }
    if let Some(c) = css {
        sel = sel.with_css(c);
    }
    Ok(sel)
}

pub(crate) fn format_node_summary(node: &AxNode) -> String {
    let name = node.name.as_deref().unwrap_or("");
    let mut s = format!("[{}]", node.role);
    if !name.is_empty() {
        s.push_str(&format!(" \"{}\"", name));
    }
    if node.state.disabled {
        s.push_str(" (disabled)");
    }
    if node.state.hidden {
        s.push_str(" (hidden)");
    }
    if let Some(level) = node.state.level {
        s.push_str(&format!(" level={level}"));
    }
    s
}

pub(crate) fn format_resolve_result(result: &ResolveResult) -> String {
    let mut out = format!(
        "Found {} match(es) [confidence: {}, strategy: {}]\n",
        result.matches.len(),
        result.confidence,
        result.method.detail,
    );
    for node in &result.matches {
        out.push_str(&format!("  {}\n", format_node_summary(node)));
    }
    out
}

pub(crate) async fn format_page_overview(page: &Page) -> String {
    let mut out = String::new();
    if let Ok(url) = page.url().await {
        out.push_str(&format!("URL: {url}\n"));
    }
    if let Ok(title) = page.title().await {
        out.push_str(&format!("Title: {title}\n"));
    }
    out.push('\n');
    if let Ok(landmarks) = page.landmarks().await {
        out.push_str(&format!("Landmarks ({}):\n", landmarks.len()));
        for lm in &landmarks {
            out.push_str(&format!("  {}\n", format_node_summary(lm)));
        }
    }
    if let Ok(headings) = page.headings().await {
        out.push_str(&format!("\nHeadings ({}):\n", headings.len()));
        for h in &headings {
            out.push_str(&format!("  {}\n", format_node_summary(h)));
        }
    }
    out
}
