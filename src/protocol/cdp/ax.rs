use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chromiumoxide::cdp::browser_protocol::accessibility::EnableParams;
use chromiumoxide::Page;

use crate::error::{Result, WebAxError};
use crate::model::node::AxNode;
use crate::model::tree::AxTree;
use crate::model::value::NodeId;
use crate::protocol::traits::AccessibilityProvider;

use super::convert::{GetFullAxTreeRaw, build_ax_tree};
use super::Registry;

pub(super) struct CdpAx {
    pub page: Arc<Page>,
    pub registry: Arc<Mutex<Registry>>,
}

#[async_trait]
impl AccessibilityProvider for CdpAx {
    async fn get_tree(&self) -> Result<AxTree> {
        self.page
            .execute(EnableParams {})
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;

        let resp = self
            .page
            .execute(GetFullAxTreeRaw { depth: None, frame_id: None })
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;

        let url = self.page.url().await.ok().flatten();
        let title = self.page.get_title().await.ok().flatten();

        let mut registry = self.registry.lock().unwrap();
        Ok(build_ax_tree(resp.result.nodes, url, title, &mut registry))
    }

    async fn query_tree(
        &self,
        accessible_name: Option<&str>,
        role: Option<&str>,
    ) -> Result<Vec<AxNode>> {
        let tree = self.get_tree().await?;
        Ok(tree
            .iter()
            .filter(|node| {
                let name_ok = accessible_name.map_or(true, |n| {
                    node.name.as_deref().map_or(false, |nn| nn.contains(n))
                });
                let role_ok = role.map_or(true, |r| node.role.as_str() == r);
                name_ok && role_ok
            })
            .cloned()
            .collect())
    }

    async fn get_node(&self, node_id: NodeId) -> Result<AxNode> {
        let tree = self.get_tree().await?;
        let found = tree.iter().find(|n| n.id == node_id).cloned();
        found.ok_or_else(|| WebAxError::NoMatch { selector: format!("node_id({})", node_id.0) })
    }
}
