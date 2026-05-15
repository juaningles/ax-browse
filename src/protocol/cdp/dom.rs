use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chromiumoxide::cdp::browser_protocol::dom::{
    BackendNodeId, FocusParams, GetBoxModelParams, GetOuterHtmlParams, ResolveNodeParams,
    ScrollIntoViewIfNeededParams,
};
use chromiumoxide::cdp::js_protocol::runtime::{CallFunctionOnParams, RemoteObjectId};
use chromiumoxide::Page;

use crate::error::{Result, WebAxError};
use crate::model::value::{NodeId, Rect};
use crate::protocol::traits::DomProvider;

use super::Registry;

pub(super) struct CdpDom {
    pub page: Arc<Page>,
    pub registry: Arc<Mutex<Registry>>,
}

impl CdpDom {
    fn lookup(&self, node_id: NodeId) -> Result<BackendNodeId> {
        self.registry.lock().unwrap().lookup(node_id)
    }

    fn alloc_dom_id(&self, backend: BackendNodeId) -> NodeId {
        let mut reg = self.registry.lock().unwrap();
        let id = NodeId(reg.next_dom_id);
        reg.next_dom_id -= 1;
        reg.node_to_backend.insert(id, backend);
        id
    }
}

#[async_trait]
impl DomProvider for CdpDom {
    async fn query_selector(&self, selector: &str) -> Result<Vec<NodeId>> {
        let elements = self
            .page
            .find_elements(selector)
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(elements.into_iter().map(|el| self.alloc_dom_id(el.backend_node_id)).collect())
    }

    async fn query_xpath(&self, xpath: &str) -> Result<Vec<NodeId>> {
        let elements = self
            .page
            .find_xpaths(xpath)
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(elements.into_iter().map(|el| self.alloc_dom_id(el.backend_node_id)).collect())
    }

    async fn outer_html(&self, node_id: NodeId) -> Result<String> {
        let bid = self.lookup(node_id)?;
        let resp = self
            .page
            .execute(GetOuterHtmlParams::builder().backend_node_id(bid).build())
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(resp.result.outer_html)
    }

    async fn attributes(&self, node_id: NodeId) -> Result<BTreeMap<String, String>> {
        let bid = self.lookup(node_id)?;
        let json = call_js(&self.page, bid,
            "function() { var r={}; for(var i=0;i<this.attributes.length;i++){ r[this.attributes[i].name]=this.attributes[i].value; } return JSON.stringify(r); }"
        ).await?;
        serde_json::from_str(&json).map_err(|e| WebAxError::Protocol(e.to_string()))
    }

    async fn text_content(&self, node_id: NodeId) -> Result<String> {
        let bid = self.lookup(node_id)?;
        call_js(&self.page, bid, "function() { return this.textContent || ''; }").await
    }

    async fn bounding_box(&self, node_id: NodeId) -> Result<Option<Rect>> {
        let bid = self.lookup(node_id)?;
        match self.page.execute(GetBoxModelParams::builder().backend_node_id(bid).build()).await {
            Ok(resp) => {
                let c = resp.result.model.content.inner();
                if c.len() < 8 { return Ok(None); }
                let x = c[0].min(c[2]).min(c[4]).min(c[6]);
                let y = c[1].min(c[3]).min(c[5]).min(c[7]);
                let max_x = c[0].max(c[2]).max(c[4]).max(c[6]);
                let max_y = c[1].max(c[3]).max(c[5]).max(c[7]);
                Ok(Some(Rect { x, y, width: max_x - x, height: max_y - y }))
            }
            Err(_) => Ok(None),
        }
    }

    async fn find_by_text(&self, text: &str, exact: bool) -> Result<Vec<NodeId>> {
        let escaped = text.replace('\'', "\\'");
        let xpath = if exact {
            format!("//*[normalize-space(text())='{escaped}']")
        } else {
            format!("//*[contains(normalize-space(text()),'{escaped}')]")
        };
        self.query_xpath(&xpath).await
    }

    async fn focus(&self, node_id: NodeId) -> Result<()> {
        let bid = self.lookup(node_id)?;
        self.page
            .execute(FocusParams::builder().backend_node_id(bid).build())
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(())
    }

    async fn scroll_into_view(&self, node_id: NodeId) -> Result<()> {
        let bid = self.lookup(node_id)?;
        self.page
            .execute(ScrollIntoViewIfNeededParams::builder().backend_node_id(bid).build())
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(())
    }
}

async fn resolve_node(page: &Page, backend_node_id: BackendNodeId) -> Result<RemoteObjectId> {
    let resp = page
        .execute(ResolveNodeParams::builder().backend_node_id(backend_node_id).build())
        .await
        .map_err(|e| WebAxError::Protocol(e.to_string()))?;
    resp.result
        .object
        .object_id
        .ok_or_else(|| WebAxError::Protocol("could not resolve node to remote object".into()))
}

async fn call_js(page: &Page, backend_node_id: BackendNodeId, func: &str) -> Result<String> {
    let obj_id = resolve_node(page, backend_node_id).await?;
    // Use page.execute() directly rather than page.evaluate_function() — the latter
    // auto-injects execution_context_id, which conflicts with object_id and causes
    // CDP error -32602 ("ObjectId, executionContextId ... must mutually exclude each other").
    let call = CallFunctionOnParams::builder()
        .function_declaration(func)
        .object_id(obj_id)
        .return_by_value(true)
        .await_promise(true)
        .build()
        .map_err(WebAxError::Protocol)?;
    let resp = page
        .execute(call)
        .await
        .map_err(|e| WebAxError::Protocol(e.to_string()))?;
    if let Some(exc) = resp.result.exception_details {
        return Err(WebAxError::Protocol(format!("JS exception: {:?}", exc.text)));
    }
    resp.result
        .result
        .value
        .ok_or_else(|| WebAxError::Protocol("call_js: no return value".into()))
        .and_then(|v| serde_json::from_value(v).map_err(|e| WebAxError::Protocol(e.to_string())))
}
