use std::time::Duration;

use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{CallToolResult, Content, ServerCapabilities, ServerInfo, Implementation, ProtocolVersion};
use rmcp::{tool, tool_router, tool_handler, ServerHandler};
use serde::Deserialize;

use super::{
    AxBrowseMcp, McpError, SelectorParams,
    build_selector, format_node_summary, format_page_overview, format_resolve_result,
    to_mcp_error,
};

// ---------------------------------------------------------------------------
// Per-tool parameter structs
// ---------------------------------------------------------------------------

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct NavigateParams {
    #[schemars(description = "URL to navigate to")]
    pub url: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SnapshotParams {
    #[schemars(description = "If true (default), return a human-readable formatted tree. If false, return JSON.")]
    #[serde(default = "default_true")]
    pub formatted: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct ClickParams {
    #[serde(flatten)]
    pub selector: SelectorParams,
    #[schemars(description = "If true, return a page snapshot after clicking. Default: false.")]
    #[serde(default)]
    pub return_snapshot: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct TypeParams {
    #[serde(flatten)]
    pub selector: SelectorParams,
    #[schemars(description = "Text to type into the element")]
    pub text: String,
    #[schemars(description = "If true, clear existing text before typing. Default: false.")]
    #[serde(default)]
    pub clear_first: bool,
    #[schemars(description = "If true, return a page snapshot after typing. Default: false.")]
    #[serde(default)]
    pub return_snapshot: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SelectOptionParams {
    #[serde(flatten)]
    pub selector: SelectorParams,
    #[schemars(description = "Value to select from the dropdown/listbox")]
    pub value: String,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct SetCheckedParams {
    #[serde(flatten)]
    pub selector: SelectorParams,
    #[schemars(description = "Whether to check (true) or uncheck (false) the element")]
    pub checked: bool,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct WaitParams {
    #[serde(flatten)]
    pub selector: SelectorParams,
    #[schemars(description = "Timeout in milliseconds. Default: 5000.")]
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub struct WaitIdleParams {
    #[schemars(description = "Timeout in milliseconds. Default: 5000.")]
    #[serde(default = "default_timeout_ms")]
    pub timeout_ms: u64,
}

fn default_true() -> bool { true }
fn default_timeout_ms() -> u64 { 5000 }

// ---------------------------------------------------------------------------
// Tool implementations
// ---------------------------------------------------------------------------

#[tool_router]
impl AxBrowseMcp {
    #[tool(description = "Navigate to a URL. Returns page overview with title, landmarks, and headings.")]
    async fn browse_navigate(
        &self,
        Parameters(params): Parameters<NavigateParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        page.navigate(&params.url).await.map_err(to_mcp_error)?;
        tokio::time::sleep(Duration::from_millis(500)).await;
        let overview = format_page_overview(page).await;
        Ok(CallToolResult::success(vec![Content::text(overview)]))
    }

    #[tool(description = "Get current page info: URL, title, landmarks, and headings. Lightweight alternative to a full snapshot.")]
    async fn browse_page_info(&self) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        let overview = format_page_overview(page).await;
        Ok(CallToolResult::success(vec![Content::text(overview)]))
    }

    #[tool(description = "Get the full accessibility tree of the current page. Use formatted=true for a readable tree, formatted=false for JSON.")]
    async fn browse_snapshot(
        &self,
        Parameters(params): Parameters<SnapshotParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        let text = if params.formatted {
            page.snapshot_formatted().await.map_err(to_mcp_error)?
        } else {
            let tree = page.snapshot().await.map_err(to_mcp_error)?;
            serde_json::to_string_pretty(&tree)
                .map_err(|e| to_mcp_error(crate::error::WebAxError::Other(e.into())))?
        };
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Find elements matching selector criteria. Returns matched nodes with confidence and strategy used.")]
    async fn browse_find(
        &self,
        Parameters(params): Parameters<SelectorParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let sel = build_selector(&params)?;
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        let result = page.find(sel).await.map_err(to_mcp_error)?;
        let text = format_resolve_result(&result);
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Click an element matching the selector. Optionally returns a page snapshot after clicking.")]
    async fn browse_click(
        &self,
        Parameters(params): Parameters<ClickParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let sel = build_selector(&params.selector)?;
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        let node = page.click(sel).await.map_err(to_mcp_error)?;
        let mut text = format!("Clicked: {}\n", format_node_summary(&node));
        if params.return_snapshot {
            tokio::time::sleep(Duration::from_millis(300)).await;
            if let Ok(snap) = page.snapshot_formatted().await {
                text.push_str(&format!("\n{snap}"));
            }
        }
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Type text into an element matching the selector (textbox, searchbox, combobox). Optionally returns a snapshot.")]
    async fn browse_type(
        &self,
        Parameters(params): Parameters<TypeParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let sel = build_selector(&params.selector)?;
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        if params.clear_first {
            let session = page.session();
            let find_result = page.find(sel.clone().first()).await.map_err(to_mcp_error)?;
            if let Some(node) = find_result.first() {
                session.input().click(node.id).await.map_err(to_mcp_error)?;
                session.input().press_key("Control+a").await.map_err(to_mcp_error)?;
                session.input().press_key("Delete").await.map_err(to_mcp_error)?;
            }
        }
        let node = page.type_into(sel, &params.text).await.map_err(to_mcp_error)?;
        let mut text = format!("Typed into: {}\n", format_node_summary(&node));
        if params.return_snapshot {
            tokio::time::sleep(Duration::from_millis(300)).await;
            if let Ok(snap) = page.snapshot_formatted().await {
                text.push_str(&format!("\n{snap}"));
            }
        }
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Select an option from a dropdown/listbox element matching the selector.")]
    async fn browse_select_option(
        &self,
        Parameters(params): Parameters<SelectOptionParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let sel = build_selector(&params.selector)?;
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        let node = page.select(sel, &params.value).await.map_err(to_mcp_error)?;
        let text = format!("Selected '{}' on: {}\n", params.value, format_node_summary(&node));
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Check or uncheck a checkbox/switch element matching the selector.")]
    async fn browse_set_checked(
        &self,
        Parameters(params): Parameters<SetCheckedParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let sel = build_selector(&params.selector)?;
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        let node = page.check(sel, params.checked).await.map_err(to_mcp_error)?;
        let action = if params.checked { "Checked" } else { "Unchecked" };
        let text = format!("{action}: {}\n", format_node_summary(&node));
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Wait for an element matching the selector to appear. Returns matched nodes or times out.")]
    async fn browse_wait(
        &self,
        Parameters(params): Parameters<WaitParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let sel = build_selector(&params.selector)?;
        let timeout = Duration::from_millis(params.timeout_ms);
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        let result = page.wait_for(sel, timeout).await.map_err(to_mcp_error)?;
        let text = format_resolve_result(&result);
        Ok(CallToolResult::success(vec![Content::text(text)]))
    }

    #[tool(description = "Wait for the page to reach idle state (no pending network requests or DOM mutations).")]
    async fn browse_wait_idle(
        &self,
        Parameters(params): Parameters<WaitIdleParams>,
    ) -> Result<CallToolResult, McpError> {
        self.ensure_page().await?;
        let timeout = Duration::from_millis(params.timeout_ms);
        let guard = self.page.lock().await;
        let page = guard.as_ref().unwrap();
        page.wait_for_idle(timeout).await.map_err(to_mcp_error)?;
        Ok(CallToolResult::success(vec![Content::text("Page is idle.\n")]))
    }
}

// ---------------------------------------------------------------------------
// ServerHandler
// ---------------------------------------------------------------------------

#[tool_handler]
impl ServerHandler for AxBrowseMcp {
    fn get_info(&self) -> ServerInfo {
        ServerInfo {
            protocol_version: ProtocolVersion::V_2024_11_05,
            capabilities: ServerCapabilities::builder().enable_tools().build(),
            server_info: Implementation {
                name: "ax-browse".into(),
                version: env!("CARGO_PKG_VERSION").into(),
            },
            instructions: Some(
                "Accessibility-first browser automation. Navigate web pages and interact \
                 with elements using ARIA roles and accessible names.\n\
                 \n\
                 Workflow: browse_navigate → browse_page_info or browse_snapshot → \
                 browse_find → browse_click / browse_type / browse_select_option / \
                 browse_set_checked.\n\
                 \n\
                 Use browse_wait to poll for dynamically loaded elements. \
                 Use browse_wait_idle to wait for the page to settle after navigation or actions."
                    .into(),
            ),
        }
    }
}
