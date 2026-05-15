use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use chromiumoxide::cdp::browser_protocol::dom::BackendNodeId;
use chromiumoxide::cdp::browser_protocol::input::{
    DispatchKeyEventParams, DispatchKeyEventType, InsertTextParams,
};
use chromiumoxide::cdp::browser_protocol::dom::{GetBoxModelParams, ResolveNodeParams};
use chromiumoxide::cdp::js_protocol::runtime::{CallFunctionOnParams, RemoteObjectId};
use chromiumoxide::layout::{ElementQuad, Point};
use chromiumoxide::Page;

use crate::error::{Result, WebAxError};
use crate::model::value::NodeId;
use crate::protocol::traits::InputProvider;

use super::Registry;

pub(super) struct CdpInput {
    pub page: Arc<Page>,
    pub registry: Arc<Mutex<Registry>>,
}

impl CdpInput {
    fn lookup(&self, node_id: NodeId) -> Result<BackendNodeId> {
        self.registry.lock().unwrap().lookup(node_id)
    }

    async fn center_of(&self, node_id: NodeId) -> Result<Point> {
        let bid = self.lookup(node_id)?;
        let resp = self
            .page
            .execute(GetBoxModelParams::builder().backend_node_id(bid).build())
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        let quad = ElementQuad::from_quad(&resp.result.model.content);
        Ok(quad.quad_center())
    }
}

#[async_trait]
impl InputProvider for CdpInput {
    async fn click(&self, node_id: NodeId) -> Result<()> {
        let point = self.center_of(node_id).await?;
        self.page
            .click(point)
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(())
    }

    async fn type_text(&self, text: &str) -> Result<()> {
        self.page
            .execute(InsertTextParams::new(text))
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(())
    }

    async fn press_key(&self, key: &str) -> Result<()> {
        let vk = virtual_key_code(key);
        let make_event = |event_type: DispatchKeyEventType| {
            let mut params = DispatchKeyEventParams::new(event_type);
            params.key = Some(key.to_owned());
            if let Some(code) = key_code(key) {
                params.code = Some(code.to_owned());
            }
            params.windows_virtual_key_code = vk;
            params
        };
        self.page
            .execute(make_event(DispatchKeyEventType::KeyDown))
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        self.page
            .execute(make_event(DispatchKeyEventType::KeyUp))
            .await
            .map_err(|e| WebAxError::Protocol(e.to_string()))?;
        Ok(())
    }

    async fn select_option(&self, node_id: NodeId, value: &str) -> Result<()> {
        let bid = self.lookup(node_id)?;
        let escaped = value.replace('\'', "\\'");
        call_js(
            &self.page,
            bid,
            &format!(
                "function() {{ \
                    var v='{escaped}'; \
                    for(var i=0;i<this.options.length;i++){{ \
                        if(this.options[i].value===v||this.options[i].text===v){{ \
                            this.selectedIndex=i; \
                            this.dispatchEvent(new Event('change',{{bubbles:true}})); \
                            return; \
                        }} \
                    }} \
                }}"
            ),
        )
        .await?;
        Ok(())
    }

    async fn set_checked(&self, node_id: NodeId, checked: bool) -> Result<()> {
        let bid = self.lookup(node_id)?;
        let val = if checked { "true" } else { "false" };
        call_js(
            &self.page,
            bid,
            &format!(
                "function() {{ \
                    if(this.checked!=={val}){{ \
                        this.checked={val}; \
                        this.dispatchEvent(new Event('change',{{bubbles:true}})); \
                    }} \
                }}"
            ),
        )
        .await?;
        Ok(())
    }

    async fn click_at(&self, x: f64, y: f64) -> Result<()> {
        self.page
            .click(Point::new(x, y))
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

async fn call_js(page: &Page, backend_node_id: BackendNodeId, func: &str) -> Result<()> {
    let obj_id = resolve_node(page, backend_node_id).await?;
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
    Ok(())
}

fn virtual_key_code(key: &str) -> Option<i64> {
    Some(match key {
        "Backspace" => 8,
        "Tab" => 9,
        "Enter" => 13,
        "Escape" => 27,
        "Space" | " " => 32,
        "PageUp" => 33,
        "PageDown" => 34,
        "End" => 35,
        "Home" => 36,
        "ArrowLeft" => 37,
        "ArrowUp" => 38,
        "ArrowRight" => 39,
        "ArrowDown" => 40,
        "Delete" => 46,
        "F1" => 112,
        "F2" => 113,
        "F3" => 114,
        "F4" => 115,
        "F5" => 116,
        "F6" => 117,
        "F7" => 118,
        "F8" => 119,
        "F9" => 120,
        "F10" => 121,
        "F11" => 122,
        "F12" => 123,
        _ => return None,
    })
}

fn key_code(key: &str) -> Option<&'static str> {
    Some(match key {
        "Backspace" => "Backspace",
        "Tab" => "Tab",
        "Enter" => "Enter",
        "Escape" => "Escape",
        "Space" | " " => "Space",
        "PageUp" => "PageUp",
        "PageDown" => "PageDown",
        "End" => "End",
        "Home" => "Home",
        "ArrowLeft" => "ArrowLeft",
        "ArrowUp" => "ArrowUp",
        "ArrowRight" => "ArrowRight",
        "ArrowDown" => "ArrowDown",
        "Delete" => "Delete",
        "F1" => "F1",
        "F2" => "F2",
        "F3" => "F3",
        "F4" => "F4",
        "F5" => "F5",
        "F6" => "F6",
        "F7" => "F7",
        "F8" => "F8",
        "F9" => "F9",
        "F10" => "F10",
        "F11" => "F11",
        "F12" => "F12",
        _ => return None,
    })
}
