use std::collections::BTreeMap;

use async_trait::async_trait;

use crate::error::Result;
use crate::model::node::AxNode;
use crate::model::tree::AxTree;
use crate::model::value::{NodeId, Rect};

#[async_trait]
pub trait BrowserSession: Send + Sync {
    fn accessibility(&self) -> &dyn AccessibilityProvider;
    fn dom(&self) -> &dyn DomProvider;
    fn input(&self) -> &dyn InputProvider;

    async fn navigate(&self, url: &str) -> Result<()>;
    async fn url(&self) -> Result<String>;
    async fn title(&self) -> Result<String>;
    async fn evaluate(&self, expression: &str) -> Result<serde_json::Value>;
    async fn close(&self) -> Result<()>;
}

#[async_trait]
pub trait AccessibilityProvider: Send + Sync {
    async fn get_tree(&self) -> Result<AxTree>;

    async fn query_tree(
        &self,
        accessible_name: Option<&str>,
        role: Option<&str>,
    ) -> Result<Vec<AxNode>>;

    async fn get_node(&self, node_id: NodeId) -> Result<AxNode>;
}

#[async_trait]
pub trait DomProvider: Send + Sync {
    async fn query_selector(&self, selector: &str) -> Result<Vec<NodeId>>;
    async fn query_xpath(&self, xpath: &str) -> Result<Vec<NodeId>>;
    async fn outer_html(&self, node_id: NodeId) -> Result<String>;
    async fn attributes(&self, node_id: NodeId) -> Result<BTreeMap<String, String>>;
    async fn text_content(&self, node_id: NodeId) -> Result<String>;
    async fn bounding_box(&self, node_id: NodeId) -> Result<Option<Rect>>;
    async fn find_by_text(&self, text: &str, exact: bool) -> Result<Vec<NodeId>>;
    async fn focus(&self, node_id: NodeId) -> Result<()>;
    async fn scroll_into_view(&self, node_id: NodeId) -> Result<()>;
}

#[async_trait]
pub trait InputProvider: Send + Sync {
    async fn click(&self, node_id: NodeId) -> Result<()>;
    async fn type_text(&self, text: &str) -> Result<()>;
    async fn press_key(&self, key: &str) -> Result<()>;
    async fn select_option(&self, node_id: NodeId, value: &str) -> Result<()>;
    async fn set_checked(&self, node_id: NodeId, checked: bool) -> Result<()>;
    async fn click_at(&self, x: f64, y: f64) -> Result<()>;
}
