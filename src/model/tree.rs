use serde::{Deserialize, Serialize};

use super::node::AxNode;
use super::role::AriaRole;
use super::selector::AxSelector;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct AxTree {
    pub root: AxNode,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub timestamp: chrono::DateTime<chrono::Utc>,
}

impl AxTree {
    pub fn iter(&self) -> impl Iterator<Item = &AxNode> {
        self.root.iter()
    }

    pub fn query(&self, selector: &AxSelector) -> Vec<&AxNode> {
        let mut results: Vec<&AxNode> = self
            .iter()
            .filter(|node| node_matches_selector(node, selector))
            .collect();

        if let Some(limit) = selector.limit {
            results.truncate(limit);
        }

        results
    }

    pub fn landmarks(&self) -> Vec<&AxNode> {
        self.iter().filter(|n| n.role.is_landmark()).collect()
    }

    pub fn headings(&self) -> Vec<&AxNode> {
        self.iter()
            .filter(|n| n.role == AriaRole::Heading)
            .collect()
    }

    pub fn find_by_role(&self, role: &AriaRole) -> Vec<&AxNode> {
        self.iter().filter(|n| &n.role == role).collect()
    }
}

fn node_matches_selector(node: &AxNode, selector: &AxSelector) -> bool {
    if let Some(role) = &selector.role {
        if &node.role != role {
            return false;
        }
    }

    if let Some(name_match) = &selector.name {
        match &node.name {
            Some(name) if name_match.matches(name) => {}
            _ => return false,
        }
    }

    if let Some(desc_match) = &selector.description {
        match &node.description {
            Some(desc) if desc_match.matches(desc) => {}
            _ => return false,
        }
    }

    if let Some(state_filter) = &selector.state {
        if !state_filter.matches(&node.state) {
            return false;
        }
    }

    if let Some(tag) = &selector.tag {
        match &node.tag {
            Some(t) if t == tag => {}
            _ => return false,
        }
    }

    if let Some((attr_name, attr_match)) = &selector.attribute {
        match node.attributes.get(attr_name) {
            Some(val) if attr_match.matches(val) => {}
            _ => return false,
        }
    }

    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::node::{AxNode, NodeSource};
    use crate::model::selector::TextMatch;
    use crate::model::state::AxState;
    use crate::model::value::NodeId;

    fn sample_tree() -> AxTree {
        AxTree {
            root: AxNode::new(NodeId(0), AriaRole::Document, NodeSource::AccessibilityTree)
                .with_name("Test Page")
                .with_children(vec![
                    AxNode::new(NodeId(1), AriaRole::Banner, NodeSource::AccessibilityTree)
                        .with_name("Header")
                        .with_children(vec![
                            AxNode::new(NodeId(2), AriaRole::Link, NodeSource::AccessibilityTree)
                                .with_name("Home"),
                        ]),
                    AxNode::new(NodeId(3), AriaRole::Navigation, NodeSource::AccessibilityTree)
                        .with_name("Main nav"),
                    AxNode::new(NodeId(4), AriaRole::Main, NodeSource::AccessibilityTree)
                        .with_name("Content")
                        .with_children(vec![
                            AxNode::new(NodeId(5), AriaRole::Heading, NodeSource::AccessibilityTree)
                                .with_name("Welcome")
                                .with_state(AxState { level: Some(1), ..Default::default() }),
                            AxNode::new(NodeId(6), AriaRole::Button, NodeSource::AccessibilityTree)
                                .with_name("Submit")
                                .with_state(AxState { focusable: true, ..Default::default() }),
                            AxNode::new(NodeId(7), AriaRole::TextBox, NodeSource::AccessibilityTree)
                                .with_name("Email")
                                .with_state(AxState { focusable: true, required: true, ..Default::default() }),
                            AxNode::new(NodeId(8), AriaRole::Heading, NodeSource::AccessibilityTree)
                                .with_name("Details")
                                .with_state(AxState { level: Some(2), ..Default::default() }),
                        ]),
                    AxNode::new(NodeId(9), AriaRole::ContentInfo, NodeSource::AccessibilityTree)
                        .with_name("Footer"),
                ]),
            url: Some("https://example.com".into()),
            title: Some("Test Page".into()),
            timestamp: chrono::Utc::now(),
        }
    }

    #[test]
    fn query_by_role() {
        let tree = sample_tree();
        let buttons = tree.query(&AxSelector::role(AriaRole::Button));
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0].name.as_deref(), Some("Submit"));
    }

    #[test]
    fn query_by_name() {
        let tree = sample_tree();
        let sel = AxSelector::named("Email");
        let results = tree.query(&sel);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].role, AriaRole::TextBox);
    }

    #[test]
    fn query_by_role_and_name() {
        let tree = sample_tree();
        let sel = AxSelector::role(AriaRole::Heading)
            .with_name(TextMatch::Exact("Welcome".into()));
        let results = tree.query(&sel);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].id, NodeId(5));
    }

    #[test]
    fn query_with_limit() {
        let tree = sample_tree();
        let sel = AxSelector::role(AriaRole::Heading).first();
        let results = tree.query(&sel);
        assert_eq!(results.len(), 1);
    }

    #[test]
    fn query_name_contains() {
        let tree = sample_tree();
        let sel = AxSelector::default();
        let sel = AxSelector { name: Some(TextMatch::Contains("mail".into())), ..sel };
        let results = tree.query(&sel);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name.as_deref(), Some("Email"));
    }

    #[test]
    fn landmarks() {
        let tree = sample_tree();
        let lm = tree.landmarks();
        let roles: Vec<&AriaRole> = lm.iter().map(|n| &n.role).collect();
        assert_eq!(roles, vec![&AriaRole::Banner, &AriaRole::Navigation, &AriaRole::Main, &AriaRole::ContentInfo]);
    }

    #[test]
    fn headings() {
        let tree = sample_tree();
        let h = tree.headings();
        assert_eq!(h.len(), 2);
        assert_eq!(h[0].name.as_deref(), Some("Welcome"));
        assert_eq!(h[1].name.as_deref(), Some("Details"));
    }

    #[test]
    fn find_by_role() {
        let tree = sample_tree();
        let links = tree.find_by_role(&AriaRole::Link);
        assert_eq!(links.len(), 1);
        assert_eq!(links[0].name.as_deref(), Some("Home"));
    }

    #[test]
    fn query_no_match() {
        let tree = sample_tree();
        let sel = AxSelector::role(AriaRole::Dialog);
        let results = tree.query(&sel);
        assert!(results.is_empty());
    }

    #[test]
    fn query_with_state_filter() {
        let tree = sample_tree();
        use crate::model::selector::StateFilter;
        let sel = AxSelector {
            state: Some(StateFilter { required: Some(true), ..Default::default() }),
            ..Default::default()
        };
        let results = tree.query(&sel);
        assert_eq!(results.len(), 1);
        assert_eq!(results[0].name.as_deref(), Some("Email"));
    }
}
