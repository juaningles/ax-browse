use std::borrow::Cow;
use std::collections::HashMap;

use chromiumoxide::cdp::browser_protocol::accessibility::AxPropertyName;
use chromiumoxide::cdp::browser_protocol::dom::BackendNodeId;
use chromiumoxide::types::{Command, Method, MethodId};
use serde::{Deserialize, Serialize};

use crate::model::node::{AxNode, NodeSource};
use crate::model::role::AriaRole;
use crate::model::state::{AxState, Tristate};
use crate::model::tree::AxTree;
use crate::model::value::NodeId;

use super::Registry;

// ---------------------------------------------------------------------------
// Lenient AX tree command — avoids strict AxPropertyName deserialization so
// Chrome AX property names unknown to chromiumoxide 0.7 (e.g. "uninteresting")
// don't cause a serde error on the whole response.
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Serialize)]
pub(super) struct GetFullAxTreeRaw {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub depth: Option<i64>,
    #[serde(skip_serializing_if = "Option::is_none", rename = "frameId")]
    pub frame_id: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct GetFullAxTreeRawReturns {
    pub nodes: Vec<RawAxNode>,
}

impl Method for GetFullAxTreeRaw {
    fn identifier(&self) -> MethodId {
        Cow::Borrowed("Accessibility.getFullAXTree")
    }
}

impl Command for GetFullAxTreeRaw {
    type Response = GetFullAxTreeRawReturns;
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct RawAxNode {
    #[serde(rename = "nodeId")]
    pub node_id: String,
    #[serde(default)]
    pub ignored: bool,
    pub role: Option<RawAxValue>,
    pub name: Option<RawAxValue>,
    #[serde(default)]
    pub properties: Vec<RawAxProperty>,
    #[serde(rename = "parentId")]
    pub parent_id: Option<String>,
    #[serde(rename = "childIds", default)]
    pub child_ids: Vec<String>,
    #[serde(rename = "backendDOMNodeId")]
    pub backend_dom_node_id: Option<BackendNodeId>,
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct RawAxValue {
    pub value: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Deserialize)]
pub(super) struct RawAxProperty {
    pub name: Option<String>,
    pub value: Option<RawAxValue>,
}

// ---------------------------------------------------------------------------
// Tree builder
// ---------------------------------------------------------------------------

pub(super) fn build_ax_tree(
    nodes: Vec<RawAxNode>,
    url: Option<String>,
    title: Option<String>,
    registry: &mut Registry,
) -> AxTree {
    let node_map: HashMap<String, RawAxNode> =
        nodes.into_iter().map(|n| (n.node_id.clone(), n)).collect();

    let root_id = node_map
        .values()
        .find(|n| n.parent_id.is_none())
        .map(|n| n.node_id.clone())
        .unwrap_or_default();

    let mut builder = TreeBuilder { node_map: &node_map, registry };
    let root = builder.convert(&root_id).unwrap_or_else(|| {
        AxNode::new(NodeId(0), AriaRole::Document, NodeSource::AccessibilityTree)
    });

    AxTree { root, url, title, timestamp: chrono::Utc::now() }
}

struct TreeBuilder<'a> {
    node_map: &'a HashMap<String, RawAxNode>,
    registry: &'a mut Registry,
}

impl<'a> TreeBuilder<'a> {
    /// Convert a single non-ignored AX node to an AxNode, hoisting children of
    /// any ignored intermediate nodes. Returns None if the node doesn't exist.
    fn convert(&mut self, ax_id: &str) -> Option<AxNode> {
        let cdp = self.node_map.get(ax_id)?.clone();
        if cdp.ignored {
            return None;
        }

        let node_id = parse_ax_node_id(&cdp.node_id);

        if let Some(bid) = cdp.backend_dom_node_id {
            self.registry.node_to_backend.insert(node_id, bid);
        }

        // For each child, flatten through ignored nodes so their visible
        // grandchildren are hoisted into this node's children list.
        let children: Vec<AxNode> = cdp
            .child_ids
            .iter()
            .flat_map(|id| self.visible_subtree(id))
            .collect();

        let role = cdp
            .role
            .as_ref()
            .and_then(|v| v.value.as_ref())
            .and_then(|v| v.as_str())
            .map(AriaRole::from_str_role)
            .unwrap_or(AriaRole::Generic);

        let name = cdp
            .name
            .as_ref()
            .and_then(|v| v.value.as_ref())
            .and_then(|v| v.as_str())
            .filter(|s| !s.is_empty())
            .map(str::to_owned);

        let state = convert_state(&cdp.properties);

        let mut node = AxNode::new(node_id, role, NodeSource::AccessibilityTree);
        node.name = name;
        node.state = state;
        node.children = children;

        Some(node)
    }

    /// Return the visible AxNode(s) rooted at `ax_id`. If `ax_id` is ignored,
    /// its children are promoted (hoisted) to the caller's level.
    fn visible_subtree(&mut self, ax_id: &str) -> Vec<AxNode> {
        let cdp = match self.node_map.get(ax_id) {
            Some(n) => n.clone(),
            None => return vec![],
        };
        if cdp.ignored {
            return cdp.child_ids.iter().flat_map(|id| self.visible_subtree(id)).collect();
        }
        match self.convert(ax_id) {
            Some(node) => vec![node],
            None => vec![],
        }
    }
}

fn parse_ax_node_id(id: &str) -> NodeId {
    NodeId(id.trim_end_matches('.').parse::<i64>().unwrap_or(0))
}

fn convert_state(props: &[RawAxProperty]) -> AxState {
    // Map known AxPropertyName strings to state fields.
    // Unknown names are silently ignored — this is intentional: Chrome may add
    // new property names (like "uninteresting") not yet in chromiumoxide's enum.
    let mut state = AxState::default();
    for p in props {
        let Some(name) = p.name.as_deref() else { continue };
        let value = p.value.as_ref();
        let bool_val = || value.and_then(|v| v.value.as_ref()).and_then(|v| v.as_bool()).unwrap_or(false);
        let str_val = || value.and_then(|v| v.value.as_ref()).and_then(|v| v.as_str());
        let i64_val = || value.and_then(|v| v.value.as_ref()).and_then(|v| v.as_i64());
        let tristate = || str_val().map(|s| match s { "true" => Tristate::True, "mixed" => Tristate::Mixed, _ => Tristate::False });

        // Validate the name is a known AxPropertyName to guide the match.
        // Unknown names produce no effect (no panic, no error).
        if let Ok(known) = name.parse::<AxPropertyName>() {
            match known {
                AxPropertyName::Checked => state.checked = tristate(),
                AxPropertyName::Disabled => state.disabled = bool_val(),
                AxPropertyName::Expanded => state.expanded = value.and_then(|v| v.value.as_ref()).and_then(|v| v.as_bool()),
                AxPropertyName::Hidden => state.hidden = bool_val(),
                AxPropertyName::Focusable => state.focusable = bool_val(),
                AxPropertyName::Focused => state.focused = bool_val(),
                AxPropertyName::Readonly => state.read_only = bool_val(),
                AxPropertyName::Required => state.required = bool_val(),
                AxPropertyName::Selected => state.selected = bool_val(),
                AxPropertyName::Busy => state.busy = bool_val(),
                AxPropertyName::Pressed => state.pressed = tristate(),
                AxPropertyName::Level => state.level = i64_val().map(|l| l as u32),
                AxPropertyName::Invalid => state.invalid = str_val().filter(|s| *s != "false").map(str::to_owned),
                AxPropertyName::HasPopup => state.has_popup = str_val().filter(|s| *s != "false").map(str::to_owned),
                _ => {}
            }
        }
        // Unknown name → silently ignored
    }
    state
}
