pub mod tools;

use std::borrow::Cow;
use std::sync::Arc;

use chromiumoxide::Browser;
use serde::Deserialize;
use tokio::sync::Mutex;
use tokio::task::JoinHandle;

use crate::error::WebAxError;
use crate::model::node::AxNode;
use crate::model::role::AriaRole;
use crate::model::selector::{AxSelector, StateFilter, TextMatch};
use crate::model::state::Tristate;
use crate::strategy::resolve::ResolveResult;
use crate::{CdpLauncher, Page};

pub type McpError = rmcp::ErrorData;

// ---------------------------------------------------------------------------
// Shared parameter types (used by tools via #[serde(flatten)])
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum NameMatch {
    Exact,
    Contains,
    Regex,
}

impl Default for NameMatch {
    fn default() -> Self {
        Self::Contains
    }
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct StateParams {
    #[schemars(description = "Filter by disabled state")]
    pub disabled: Option<bool>,
    #[schemars(description = "Filter by expanded state")]
    pub expanded: Option<bool>,
    #[schemars(description = "Filter by focusable state")]
    pub focusable: Option<bool>,
    #[schemars(description = "Filter by hidden state")]
    pub hidden: Option<bool>,
    #[schemars(description = "Filter by selected state")]
    pub selected: Option<bool>,
    #[schemars(description = "Filter by busy state")]
    pub busy: Option<bool>,
    #[schemars(description = "Filter by required state")]
    pub required: Option<bool>,
    #[schemars(description = "Filter by checked state: true, false, or mixed")]
    pub checked: Option<String>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct SelectorParams {
    #[schemars(description = "ARIA role (e.g. button, link, textbox, heading, navigation)")]
    pub role: Option<String>,
    #[schemars(description = "Accessible name to match")]
    pub name: Option<String>,
    #[schemars(description = "How to match the name: exact, contains (default), or regex")]
    pub name_match: Option<NameMatch>,
    #[schemars(description = "Accessible description to match")]
    pub description: Option<String>,
    #[schemars(description = "Visible text content to match")]
    pub text: Option<String>,
    #[schemars(description = "CSS selector fallback")]
    pub css: Option<String>,
    #[schemars(description = "XPath expression fallback")]
    pub xpath: Option<String>,
    #[schemars(description = "HTML tag name filter")]
    pub tag: Option<String>,
    #[schemars(description = "Filter by element state")]
    pub state: Option<StateParams>,
    #[schemars(description = "Max number of results to return")]
    pub limit: Option<usize>,
}

// ---------------------------------------------------------------------------
// Server struct
// ---------------------------------------------------------------------------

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

    pub async fn shutdown(&self) {
        if let Some(page) = self.page.lock().await.take() {
            let _ = page.session().close().await;
        }
        self._browser_handle.abort();
    }
}

// ---------------------------------------------------------------------------
// Error mapping
// ---------------------------------------------------------------------------

pub fn to_mcp_error(e: WebAxError) -> McpError {
    let code = match &e {
        WebAxError::NoMatch { .. } => -32001,
        WebAxError::AmbiguousMatch { .. } => -32002,
        WebAxError::NotInteractable { .. } => -32003,
        WebAxError::Timeout { .. } => -32004,
        _ => -32603,
    };
    rmcp::ErrorData::new(
        rmcp::model::ErrorCode(code),
        Cow::from(e.to_string()),
        None,
    )
}

// ---------------------------------------------------------------------------
// Selector construction from flat params
// ---------------------------------------------------------------------------

pub fn tristate_from_str(s: &str) -> Result<Tristate, McpError> {
    match s {
        "true" => Ok(Tristate::True),
        "false" => Ok(Tristate::False),
        "mixed" => Ok(Tristate::Mixed),
        other => Err(rmcp::ErrorData::new(
            rmcp::model::ErrorCode(-32602),
            Cow::from(format!(
                "invalid checked value: {other} (use true, false, or mixed)"
            )),
            None,
        )),
    }
}

pub fn build_selector(params: &SelectorParams) -> Result<AxSelector, McpError> {
    let mut sel = AxSelector::default();

    if let Some(r) = &params.role {
        sel = sel.with_role(AriaRole::from_str_role(r));
    }

    if let Some(n) = &params.name {
        let tm = match params.name_match.as_ref().unwrap_or(&NameMatch::Contains) {
            NameMatch::Exact => TextMatch::Exact(n.clone()),
            NameMatch::Contains => TextMatch::Contains(n.clone()),
            NameMatch::Regex => TextMatch::Regex(n.clone()),
        };
        sel = sel.with_name(tm);
    }

    if let Some(d) = &params.description {
        sel.description = Some(TextMatch::Contains(d.clone()));
    }

    if let Some(t) = &params.text {
        sel = sel.with_text(TextMatch::Contains(t.clone()));
    }

    if let Some(c) = &params.css {
        sel = sel.with_css(c.clone());
    }

    if let Some(x) = &params.xpath {
        sel.xpath = Some(x.clone());
    }

    if let Some(t) = &params.tag {
        sel = sel.with_tag(t.clone());
    }

    if let Some(sp) = &params.state {
        let checked = match &sp.checked {
            Some(s) => Some(tristate_from_str(s)?),
            None => None,
        };
        sel = sel.with_state(StateFilter {
            disabled: sp.disabled,
            expanded: sp.expanded,
            focusable: sp.focusable,
            hidden: sp.hidden,
            selected: sp.selected,
            busy: sp.busy,
            required: sp.required,
            checked,
        });
    }

    if let Some(limit) = params.limit {
        sel.limit = Some(limit);
    }

    Ok(sel)
}

// ---------------------------------------------------------------------------
// Formatting helpers
// ---------------------------------------------------------------------------

pub fn format_node_summary(node: &AxNode) -> String {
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

pub fn format_resolve_result(result: &ResolveResult) -> String {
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

pub async fn format_page_overview(page: &Page) -> String {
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

// ---------------------------------------------------------------------------
// Unit tests
// ---------------------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn build_selector_role_only() {
        let params = SelectorParams {
            role: Some("button".into()),
            ..Default::default()
        };
        let sel = build_selector(&params).unwrap();
        assert_eq!(sel.role, Some(AriaRole::Button));
        assert!(sel.name.is_none());
    }

    #[test]
    fn build_selector_name_exact() {
        let params = SelectorParams {
            name: Some("Submit".into()),
            name_match: Some(NameMatch::Exact),
            ..Default::default()
        };
        let sel = build_selector(&params).unwrap();
        assert!(matches!(sel.name, Some(TextMatch::Exact(ref s)) if s == "Submit"));
    }

    #[test]
    fn build_selector_name_default_contains() {
        let params = SelectorParams {
            name: Some("Search".into()),
            ..Default::default()
        };
        let sel = build_selector(&params).unwrap();
        assert!(matches!(sel.name, Some(TextMatch::Contains(ref s)) if s == "Search"));
    }

    #[test]
    fn build_selector_with_state() {
        let params = SelectorParams {
            state: Some(StateParams {
                disabled: Some(true),
                checked: Some("mixed".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let sel = build_selector(&params).unwrap();
        let sf = sel.state.unwrap();
        assert_eq!(sf.disabled, Some(true));
        assert_eq!(sf.checked, Some(Tristate::Mixed));
    }

    #[test]
    fn build_selector_invalid_checked() {
        let params = SelectorParams {
            state: Some(StateParams {
                checked: Some("invalid".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        assert!(build_selector(&params).is_err());
    }

    #[test]
    fn build_selector_full() {
        let params = SelectorParams {
            role: Some("textbox".into()),
            name: Some("Email".into()),
            name_match: Some(NameMatch::Contains),
            css: Some("input.email".into()),
            limit: Some(1),
            ..Default::default()
        };
        let sel = build_selector(&params).unwrap();
        assert_eq!(sel.role, Some(AriaRole::TextBox));
        assert!(sel.css.is_some());
        assert_eq!(sel.limit, Some(1));
    }

    #[test]
    fn tristate_parsing() {
        assert_eq!(tristate_from_str("true").unwrap(), Tristate::True);
        assert_eq!(tristate_from_str("false").unwrap(), Tristate::False);
        assert_eq!(tristate_from_str("mixed").unwrap(), Tristate::Mixed);
        assert!(tristate_from_str("yes").is_err());
    }

    #[test]
    fn format_node_summary_basic() {
        use crate::model::node::NodeSource;
        use crate::model::value::NodeId;

        let node = AxNode::new(NodeId(1), AriaRole::Button, NodeSource::AccessibilityTree)
            .with_name("Submit");
        assert_eq!(format_node_summary(&node), "[button] \"Submit\"");
    }

    #[test]
    fn format_node_summary_with_state() {
        use crate::model::node::NodeSource;
        use crate::model::state::AxState;
        use crate::model::value::NodeId;

        let node = AxNode::new(NodeId(1), AriaRole::Button, NodeSource::AccessibilityTree)
            .with_name("Save")
            .with_state(AxState { disabled: true, ..Default::default() });
        assert_eq!(format_node_summary(&node), "[button] \"Save\" (disabled)");
    }
}
