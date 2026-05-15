use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::role::AriaRole;
use super::state::AxState;
use super::value::{AxValue, NodeId, Rect};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeSource {
    AccessibilityTree,
    SemanticHtml,
    CssText,
    Coordinate,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AxNode {
    pub id: NodeId,
    pub role: AriaRole,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<AxValue>,
    #[serde(default)]
    pub state: AxState,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub attributes: BTreeMap<String, String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bounds: Option<Rect>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<AxNode>,
    pub source: NodeSource,
}

impl AxNode {
    pub fn new(id: NodeId, role: AriaRole, source: NodeSource) -> Self {
        Self {
            id,
            role,
            name: None,
            description: None,
            value: None,
            state: AxState::default(),
            tag: None,
            attributes: BTreeMap::new(),
            bounds: None,
            children: Vec::new(),
            source,
        }
    }

    pub fn with_name(mut self, name: impl Into<String>) -> Self {
        self.name = Some(name.into());
        self
    }

    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn with_children(mut self, children: Vec<AxNode>) -> Self {
        self.children = children;
        self
    }

    pub fn with_state(mut self, state: AxState) -> Self {
        self.state = state;
        self
    }

    pub fn iter(&self) -> AxNodeIter<'_> {
        AxNodeIter {
            stack: vec![self],
        }
    }
}

pub struct AxNodeIter<'a> {
    stack: Vec<&'a AxNode>,
}

impl<'a> Iterator for AxNodeIter<'a> {
    type Item = &'a AxNode;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.stack.pop()?;
        for child in node.children.iter().rev() {
            self.stack.push(child);
        }
        Some(node)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_node() -> AxNode {
        AxNode::new(NodeId(1), AriaRole::Main, NodeSource::AccessibilityTree)
            .with_name("Main content")
            .with_children(vec![
                AxNode::new(NodeId(2), AriaRole::Button, NodeSource::AccessibilityTree)
                    .with_name("Submit"),
                AxNode::new(NodeId(3), AriaRole::TextBox, NodeSource::AccessibilityTree)
                    .with_name("Email"),
            ])
    }

    #[test]
    fn depth_first_iteration() {
        let node = sample_node();
        let ids: Vec<i64> = node.iter().map(|n| n.id.0).collect();
        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn builder_pattern() {
        let node = AxNode::new(NodeId(1), AriaRole::Button, NodeSource::CssText)
            .with_name("Click me")
            .with_tag("button");
        assert_eq!(node.name.as_deref(), Some("Click me"));
        assert_eq!(node.tag.as_deref(), Some("button"));
        assert_eq!(node.source, NodeSource::CssText);
    }

    #[test]
    fn serde_roundtrip() {
        let node = sample_node();
        let json = serde_json::to_string(&node).unwrap();
        let back: AxNode = serde_json::from_str(&json).unwrap();
        assert_eq!(back.id, node.id);
        assert_eq!(back.role, node.role);
        assert_eq!(back.children.len(), 2);
    }
}
