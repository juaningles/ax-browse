use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;

use crate::error::{Result, WebAxError};
use crate::model::node::{AxNode, NodeSource};
use crate::model::role::AriaRole;
use crate::model::tree::AxTree;
use crate::model::value::{NodeId, Rect};
use crate::protocol::traits::{
    AccessibilityProvider, BrowserSession, DomProvider, InputProvider,
};

#[derive(Debug, Clone)]
pub struct ActionRecord {
    pub action: String,
    pub target: Option<NodeId>,
    pub detail: String,
}

#[derive(Debug)]
struct SharedState {
    tree: AxTree,
    url: String,
    title: String,
    dom_nodes: BTreeMap<NodeId, MockDomNode>,
    css_responses: BTreeMap<String, Vec<NodeId>>,
    xpath_responses: BTreeMap<String, Vec<NodeId>>,
    text_search_responses: BTreeMap<String, Vec<NodeId>>,
    actions: Mutex<Vec<ActionRecord>>,
}

pub struct MockSession {
    state: Arc<SharedState>,
    ax: MockAx,
    dom: MockDomImpl,
    input_impl: MockInputImpl,
}

#[derive(Debug, Clone)]
pub struct MockDomNode {
    pub node_id: NodeId,
    pub tag: String,
    pub attributes: BTreeMap<String, String>,
    pub text_content: String,
    pub outer_html: String,
    pub bounds: Option<Rect>,
}

impl MockSession {
    pub fn new(tree: AxTree) -> Self {
        let url = tree.url.clone().unwrap_or_default();
        let title = tree.title.clone().unwrap_or_default();
        let state = Arc::new(SharedState {
            tree,
            url,
            title,
            dom_nodes: BTreeMap::new(),
            css_responses: BTreeMap::new(),
            xpath_responses: BTreeMap::new(),
            text_search_responses: BTreeMap::new(),
            actions: Mutex::new(Vec::new()),
        });
        Self {
            ax: MockAx(Arc::clone(&state)),
            dom: MockDomImpl(Arc::clone(&state)),
            input_impl: MockInputImpl(Arc::clone(&state)),
            state,
        }
    }

    pub fn with_css_response(self, selector: impl Into<String>, nodes: Vec<NodeId>) -> Self {
        self.with_state_mut(|s| { s.css_responses.insert(selector.into(), nodes); })
    }

    pub fn with_xpath_response(self, xpath: impl Into<String>, nodes: Vec<NodeId>) -> Self {
        self.with_state_mut(|s| { s.xpath_responses.insert(xpath.into(), nodes); })
    }

    pub fn with_text_search(self, text: impl Into<String>, nodes: Vec<NodeId>) -> Self {
        self.with_state_mut(|s| { s.text_search_responses.insert(text.into(), nodes); })
    }

    pub fn with_dom_node(self, node: MockDomNode) -> Self {
        self.with_state_mut(|s| { s.dom_nodes.insert(node.node_id, node); })
    }

    fn with_state_mut(self, f: impl FnOnce(&mut SharedState)) -> Self {
        // Explicitly drop the sub-impl Arc clones so try_unwrap sees a single strong ref.
        let Self { state, ax, dom, input_impl } = self;
        drop(ax);
        drop(dom);
        drop(input_impl);
        let mut state = Arc::try_unwrap(state)
            .expect("MockSession builder methods must be called before cloning Arc");
        f(&mut state);
        let state = Arc::new(state);
        Self {
            ax: MockAx(Arc::clone(&state)),
            dom: MockDomImpl(Arc::clone(&state)),
            input_impl: MockInputImpl(Arc::clone(&state)),
            state,
        }
    }

    pub fn actions(&self) -> Vec<ActionRecord> {
        self.state.actions.lock().unwrap().clone()
    }
}

struct MockAx(Arc<SharedState>);
struct MockDomImpl(Arc<SharedState>);
struct MockInputImpl(Arc<SharedState>);

#[async_trait]
impl BrowserSession for MockSession {
    fn accessibility(&self) -> &dyn AccessibilityProvider {
        &self.ax
    }

    fn dom(&self) -> &dyn DomProvider {
        &self.dom
    }

    fn input(&self) -> &dyn InputProvider {
        &self.input_impl
    }

    async fn navigate(&self, url: &str) -> Result<()> {
        self.state.actions.lock().unwrap().push(ActionRecord {
            action: "navigate".into(),
            target: None,
            detail: url.into(),
        });
        Ok(())
    }

    async fn url(&self) -> Result<String> {
        Ok(self.state.url.clone())
    }

    async fn title(&self) -> Result<String> {
        Ok(self.state.title.clone())
    }

    async fn evaluate(&self, expression: &str) -> Result<serde_json::Value> {
        self.state.actions.lock().unwrap().push(ActionRecord {
            action: "evaluate".into(),
            target: None,
            detail: expression.into(),
        });
        Ok(serde_json::Value::Null)
    }

    async fn close(&self) -> Result<()> {
        self.state.actions.lock().unwrap().push(ActionRecord {
            action: "close".into(),
            target: None,
            detail: String::new(),
        });
        Ok(())
    }
}

#[async_trait]
impl AccessibilityProvider for MockAx {
    async fn get_tree(&self) -> Result<AxTree> {
        Ok(self.0.tree.clone())
    }

    async fn query_tree(
        &self,
        accessible_name: Option<&str>,
        role: Option<&str>,
    ) -> Result<Vec<AxNode>> {
        let results: Vec<AxNode> = self.0.tree.iter()
            .filter(|node| {
                if let Some(name) = accessible_name {
                    match &node.name {
                        Some(n) if n == name => {}
                        _ => return false,
                    }
                }
                if let Some(role_str) = role {
                    if node.role.to_string() != role_str {
                        return false;
                    }
                }
                true
            })
            .cloned()
            .collect();
        Ok(results)
    }

    async fn get_node(&self, node_id: NodeId) -> Result<AxNode> {
        self.0.tree.iter()
            .find(|n| n.id == node_id)
            .cloned()
            .ok_or(WebAxError::NoMatch {
                selector: format!("node_id={}", node_id.0),
            })
    }
}

#[async_trait]
impl DomProvider for MockDomImpl {
    async fn query_selector(&self, selector: &str) -> Result<Vec<NodeId>> {
        Ok(self.0.css_responses.get(selector).cloned().unwrap_or_default())
    }

    async fn query_xpath(&self, xpath: &str) -> Result<Vec<NodeId>> {
        Ok(self.0.xpath_responses.get(xpath).cloned().unwrap_or_default())
    }

    async fn outer_html(&self, node_id: NodeId) -> Result<String> {
        self.0.dom_nodes.get(&node_id)
            .map(|n| n.outer_html.clone())
            .ok_or(WebAxError::NoMatch { selector: format!("node_id={}", node_id.0) })
    }

    async fn attributes(&self, node_id: NodeId) -> Result<BTreeMap<String, String>> {
        self.0.dom_nodes.get(&node_id)
            .map(|n| n.attributes.clone())
            .ok_or(WebAxError::NoMatch { selector: format!("node_id={}", node_id.0) })
    }

    async fn text_content(&self, node_id: NodeId) -> Result<String> {
        self.0.dom_nodes.get(&node_id)
            .map(|n| n.text_content.clone())
            .ok_or(WebAxError::NoMatch { selector: format!("node_id={}", node_id.0) })
    }

    async fn bounding_box(&self, node_id: NodeId) -> Result<Option<Rect>> {
        Ok(self.0.dom_nodes.get(&node_id).and_then(|n| n.bounds))
    }

    async fn find_by_text(&self, text: &str, _exact: bool) -> Result<Vec<NodeId>> {
        Ok(self.0.text_search_responses.get(text).cloned().unwrap_or_default())
    }

    async fn focus(&self, node_id: NodeId) -> Result<()> {
        self.0.actions.lock().unwrap().push(ActionRecord {
            action: "focus".into(),
            target: Some(node_id),
            detail: String::new(),
        });
        Ok(())
    }

    async fn scroll_into_view(&self, node_id: NodeId) -> Result<()> {
        self.0.actions.lock().unwrap().push(ActionRecord {
            action: "scroll_into_view".into(),
            target: Some(node_id),
            detail: String::new(),
        });
        Ok(())
    }
}

#[async_trait]
impl InputProvider for MockInputImpl {
    async fn click(&self, node_id: NodeId) -> Result<()> {
        self.0.actions.lock().unwrap().push(ActionRecord {
            action: "click".into(),
            target: Some(node_id),
            detail: String::new(),
        });
        Ok(())
    }

    async fn type_text(&self, text: &str) -> Result<()> {
        self.0.actions.lock().unwrap().push(ActionRecord {
            action: "type_text".into(),
            target: None,
            detail: text.into(),
        });
        Ok(())
    }

    async fn press_key(&self, key: &str) -> Result<()> {
        self.0.actions.lock().unwrap().push(ActionRecord {
            action: "press_key".into(),
            target: None,
            detail: key.into(),
        });
        Ok(())
    }

    async fn select_option(&self, node_id: NodeId, value: &str) -> Result<()> {
        self.0.actions.lock().unwrap().push(ActionRecord {
            action: "select_option".into(),
            target: Some(node_id),
            detail: value.into(),
        });
        Ok(())
    }

    async fn set_checked(&self, node_id: NodeId, checked: bool) -> Result<()> {
        self.0.actions.lock().unwrap().push(ActionRecord {
            action: "set_checked".into(),
            target: Some(node_id),
            detail: checked.to_string(),
        });
        Ok(())
    }

    async fn click_at(&self, x: f64, y: f64) -> Result<()> {
        self.0.actions.lock().unwrap().push(ActionRecord {
            action: "click_at".into(),
            target: None,
            detail: format!("{x},{y}"),
        });
        Ok(())
    }
}

pub fn sample_login_tree() -> AxTree {
    AxTree {
        root: AxNode::new(NodeId(0), AriaRole::Document, NodeSource::AccessibilityTree)
            .with_name("Login Page")
            .with_children(vec![
                AxNode::new(NodeId(1), AriaRole::Banner, NodeSource::AccessibilityTree)
                    .with_name("Header"),
                AxNode::new(NodeId(2), AriaRole::Main, NodeSource::AccessibilityTree)
                    .with_name("Main")
                    .with_children(vec![
                        AxNode::new(NodeId(3), AriaRole::Heading, NodeSource::AccessibilityTree)
                            .with_name("Sign In")
                            .with_state(crate::model::state::AxState {
                                level: Some(1),
                                ..Default::default()
                            }),
                        AxNode::new(NodeId(4), AriaRole::Form, NodeSource::AccessibilityTree)
                            .with_name("Login form")
                            .with_children(vec![
                                AxNode::new(NodeId(5), AriaRole::TextBox, NodeSource::AccessibilityTree)
                                    .with_name("Email address")
                                    .with_tag("input")
                                    .with_state(crate::model::state::AxState {
                                        focusable: true,
                                        required: true,
                                        ..Default::default()
                                    }),
                                AxNode::new(NodeId(6), AriaRole::TextBox, NodeSource::AccessibilityTree)
                                    .with_name("Password")
                                    .with_tag("input")
                                    .with_state(crate::model::state::AxState {
                                        focusable: true,
                                        required: true,
                                        ..Default::default()
                                    }),
                                AxNode::new(NodeId(7), AriaRole::CheckBox, NodeSource::AccessibilityTree)
                                    .with_name("Remember me")
                                    .with_state(crate::model::state::AxState {
                                        focusable: true,
                                        checked: Some(crate::model::state::Tristate::False),
                                        ..Default::default()
                                    }),
                                AxNode::new(NodeId(8), AriaRole::Button, NodeSource::AccessibilityTree)
                                    .with_name("Sign in")
                                    .with_tag("button")
                                    .with_state(crate::model::state::AxState {
                                        focusable: true,
                                        ..Default::default()
                                    }),
                            ]),
                        AxNode::new(NodeId(9), AriaRole::Link, NodeSource::AccessibilityTree)
                            .with_name("Forgot password?"),
                    ]),
                AxNode::new(NodeId(10), AriaRole::ContentInfo, NodeSource::AccessibilityTree)
                    .with_name("Footer"),
            ]),
        url: Some("https://example.com/login".into()),
        title: Some("Login Page".into()),
        timestamp: chrono::Utc::now(),
    }
}

pub fn sample_poor_accessibility_tree() -> AxTree {
    AxTree {
        root: AxNode::new(NodeId(0), AriaRole::Document, NodeSource::AccessibilityTree)
            .with_children(vec![
                AxNode::new(NodeId(1), AriaRole::Generic, NodeSource::AccessibilityTree)
                    .with_tag("div")
                    .with_children(vec![
                        AxNode::new(NodeId(2), AriaRole::Generic, NodeSource::AccessibilityTree)
                            .with_tag("div"),
                        AxNode::new(NodeId(3), AriaRole::Generic, NodeSource::AccessibilityTree)
                            .with_tag("div"),
                    ]),
            ]),
        url: Some("https://example.com/bad".into()),
        title: None,
        timestamp: chrono::Utc::now(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn mock_session_get_tree() {
        let tree = sample_login_tree();
        let session = MockSession::new(tree.clone());
        let result = session.accessibility().get_tree().await.unwrap();
        assert_eq!(result.title, tree.title);
    }

    #[tokio::test]
    async fn mock_session_query_tree() {
        let session = MockSession::new(sample_login_tree());
        let buttons = session
            .accessibility()
            .query_tree(Some("Sign in"), None)
            .await
            .unwrap();
        assert_eq!(buttons.len(), 1);
        assert_eq!(buttons[0].role, AriaRole::Button);
    }

    #[tokio::test]
    async fn mock_session_css_response() {
        let session = MockSession::new(sample_login_tree())
            .with_css_response("button.primary", vec![NodeId(8)]);
        let results = session.dom().query_selector("button.primary").await.unwrap();
        assert_eq!(results, vec![NodeId(8)]);
    }

    #[tokio::test]
    async fn mock_session_records_actions() {
        let session = MockSession::new(sample_login_tree());
        session.input().click(NodeId(8)).await.unwrap();
        session.input().type_text("hello").await.unwrap();
        let actions = session.actions();
        assert_eq!(actions.len(), 2);
        assert_eq!(actions[0].action, "click");
        assert_eq!(actions[1].action, "type_text");
    }

    #[tokio::test]
    async fn mock_session_url_title() {
        let session = MockSession::new(sample_login_tree());
        assert_eq!(session.url().await.unwrap(), "https://example.com/login");
        assert_eq!(session.title().await.unwrap(), "Login Page");
    }
}
