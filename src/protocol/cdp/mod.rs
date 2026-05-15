pub mod ax;
pub mod convert;
pub mod dom;
pub mod input;

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chromiumoxide::cdp::browser_protocol::dom::BackendNodeId;
use chromiumoxide::{Browser, BrowserConfig, Page};
use futures::StreamExt;

use crate::error::{Result, WebAxError};
use crate::model::value::NodeId;
use crate::protocol::traits::{AccessibilityProvider, BrowserSession, DomProvider, InputProvider};

use self::ax::CdpAx;
use self::dom::CdpDom;
use self::input::CdpInput;

pub(super) struct Registry {
    pub node_to_backend: HashMap<NodeId, BackendNodeId>,
    pub next_dom_id: i64,
}

impl Registry {
    fn new() -> Self {
        Self { node_to_backend: HashMap::new(), next_dom_id: -1 }
    }

    pub fn lookup(&self, node_id: NodeId) -> Result<BackendNodeId> {
        self.node_to_backend
            .get(&node_id)
            .copied()
            .ok_or_else(|| WebAxError::Protocol(format!("unknown node id {}", node_id.0)))
    }
}

pub struct CdpSession {
    page: Arc<Page>,
    #[allow(dead_code)]
    registry: Arc<Mutex<Registry>>,
    ax: CdpAx,
    dom: CdpDom,
    input_impl: CdpInput,
}

impl CdpSession {
    pub fn new(page: Page) -> Self {
        let page = Arc::new(page);
        let registry = Arc::new(Mutex::new(Registry::new()));
        let ax = CdpAx { page: Arc::clone(&page), registry: Arc::clone(&registry) };
        let dom = CdpDom { page: Arc::clone(&page), registry: Arc::clone(&registry) };
        let input_impl = CdpInput { page: Arc::clone(&page), registry: Arc::clone(&registry) };
        Self { page, registry, ax, dom, input_impl }
    }
}

#[async_trait]
impl BrowserSession for CdpSession {
    fn accessibility(&self) -> &dyn AccessibilityProvider { &self.ax }
    fn dom(&self) -> &dyn DomProvider { &self.dom }
    fn input(&self) -> &dyn InputProvider { &self.input_impl }

    async fn navigate(&self, url: &str) -> Result<()> {
        self.page
            .goto(url)
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(())
    }

    async fn url(&self) -> Result<String> {
        self.page
            .url()
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?
            .ok_or_else(|| WebAxError::Protocol("no URL".into()))
    }

    async fn title(&self) -> Result<String> {
        self.page
            .get_title()
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?
            .ok_or_else(|| WebAxError::Protocol("no title".into()))
    }

    async fn evaluate(&self, expression: &str) -> Result<serde_json::Value> {
        self.page
            .evaluate(expression)
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?
            .into_value()
            .map_err(|e| WebAxError::Protocol(e.to_string()))
    }

    async fn close(&self) -> Result<()> {
        // Best-effort: drop happens when session is dropped.
        Ok(())
    }
}

pub struct CdpLauncher {
    exe_path: Option<PathBuf>,
}

impl Default for CdpLauncher {
    fn default() -> Self { Self::new() }
}

impl CdpLauncher {
    pub fn new() -> Self {
        Self { exe_path: None }
    }

    pub fn with_executable(path: impl Into<PathBuf>) -> Self {
        Self { exe_path: Some(path.into()) }
    }

    pub async fn launch(self) -> Result<(Browser, tokio::task::JoinHandle<()>)> {
        let exe = self.exe_path.unwrap_or_else(|| {
            std::env::var("CHROMIUM_PATH")
                .map(PathBuf::from)
                .unwrap_or_else(|_| PathBuf::from("chromium"))
        });

        let config = BrowserConfig::builder()
            .chrome_executable(exe)
            .no_sandbox()
            .arg("--disable-gpu")
            .arg("--disable-dev-shm-usage")
            .arg("--disable-setuid-sandbox")
            .build()
            .map_err(WebAxError::Protocol)?;

        let (browser, mut handler) = Browser::launch(config)
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;

        let handle = tokio::spawn(async move {
            while handler.next().await.is_some() {}
        });

        Ok((browser, handle))
    }
}

pub async fn new_session(browser: &Browser, url: &str) -> Result<CdpSession> {
    let page = browser
        .new_page(url)
        .await
        .map_err(|e| WebAxError::Protocol(e.to_string()))?;
    Ok(CdpSession::new(page))
}
