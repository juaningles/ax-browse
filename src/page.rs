use std::time::Duration;

use crate::error::Result;
use crate::interaction;
use crate::model::node::AxNode;
use crate::model::selector::AxSelector;
use crate::model::state::AxState;
use crate::model::tree::AxTree;
use crate::protocol::traits::BrowserSession;
use crate::snapshot;
use crate::strategy::resolve::ResolveResult;
use crate::strategy::StrategyChain;
use crate::wait;

pub struct Page {
    session: Box<dyn BrowserSession>,
    chain: StrategyChain,
}

impl Page {
    pub fn new(session: impl BrowserSession + 'static) -> Self {
        Self {
            session: Box::new(session),
            chain: StrategyChain::accessibility_first(),
        }
    }

    pub fn with_strategy_chain(
        session: impl BrowserSession + 'static,
        chain: StrategyChain,
    ) -> Self {
        Self {
            session: Box::new(session),
            chain,
        }
    }

    // --- Discovery ---

    pub async fn find(&self, selector: AxSelector) -> Result<ResolveResult> {
        self.chain.resolve(&selector, self.session.as_ref()).await
    }

    pub async fn find_one(&self, selector: AxSelector) -> Result<AxNode> {
        let result = self.find(selector.clone().first()).await?;
        result.exactly_one().cloned()
    }

    pub async fn snapshot(&self) -> Result<AxTree> {
        snapshot::take_snapshot(self.session.as_ref()).await
    }

    pub async fn snapshot_formatted(&self) -> Result<String> {
        let tree = self.snapshot().await?;
        Ok(snapshot::format_tree(&tree))
    }

    pub async fn landmarks(&self) -> Result<Vec<AxNode>> {
        let tree = self.snapshot().await?;
        Ok(tree.landmarks().into_iter().cloned().collect())
    }

    pub async fn headings(&self) -> Result<Vec<AxNode>> {
        let tree = self.snapshot().await?;
        Ok(tree.headings().into_iter().cloned().collect())
    }

    // --- Interaction ---

    pub async fn click(&self, selector: AxSelector) -> Result<AxNode> {
        let node = self.find_one(selector).await?;
        interaction::click_node(self.session.as_ref(), &node).await?;
        Ok(node)
    }

    pub async fn type_into(&self, selector: AxSelector, text: &str) -> Result<AxNode> {
        let node = self.find_one(selector).await?;
        interaction::type_into_node(self.session.as_ref(), &node, text).await?;
        Ok(node)
    }

    pub async fn select(&self, selector: AxSelector, value: &str) -> Result<AxNode> {
        let node = self.find_one(selector).await?;
        interaction::select_option_on_node(self.session.as_ref(), &node, value).await?;
        Ok(node)
    }

    pub async fn check(&self, selector: AxSelector, checked: bool) -> Result<AxNode> {
        let node = self.find_one(selector).await?;
        interaction::set_checked_on_node(self.session.as_ref(), &node, checked).await?;
        Ok(node)
    }

    // --- State ---

    pub async fn state(&self, selector: AxSelector) -> Result<AxState> {
        let node = self.find_one(selector).await?;
        Ok(node.state)
    }

    // --- Waiting ---

    pub async fn wait_for(
        &self,
        selector: AxSelector,
        timeout: Duration,
    ) -> Result<ResolveResult> {
        wait::wait_for_element(&self.chain, self.session.as_ref(), &selector, timeout).await
    }

    pub async fn wait_for_idle(&self, timeout: Duration) -> Result<()> {
        wait::wait_for_idle(self.session.as_ref(), timeout).await
    }

    // --- Navigation ---

    pub async fn navigate(&self, url: &str) -> Result<()> {
        self.session.navigate(url).await
    }

    pub async fn url(&self) -> Result<String> {
        self.session.url().await
    }

    pub async fn title(&self) -> Result<String> {
        self.session.title().await
    }

    // --- Utilities ---

    pub fn session(&self) -> &dyn BrowserSession {
        self.session.as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::error::WebAxError;
    use crate::model::role::AriaRole;
    use crate::model::selector::TextMatch;
    use crate::protocol::mock::{sample_login_tree, MockSession};

    fn login_page() -> Page {
        Page::new(MockSession::new(sample_login_tree()))
    }

    #[tokio::test]
    async fn find_button_by_role_and_name() {
        let page = login_page();
        let result = page
            .find(AxSelector::role(AriaRole::Button).with_name(TextMatch::Exact("Sign in".into())))
            .await
            .unwrap();
        assert_eq!(result.matches.len(), 1);
        assert_eq!(result.matches[0].name.as_deref(), Some("Sign in"));
    }

    #[tokio::test]
    async fn find_one_textbox() {
        let page = login_page();
        let node = page
            .find_one(AxSelector::named("Email address").with_role(AriaRole::TextBox))
            .await
            .unwrap();
        assert_eq!(node.role, AriaRole::TextBox);
    }

    #[tokio::test]
    async fn click_button() {
        let page = login_page();
        let node = page
            .click(AxSelector::role(AriaRole::Button).with_name(TextMatch::Exact("Sign in".into())))
            .await
            .unwrap();
        assert_eq!(node.role, AriaRole::Button);
    }

    #[tokio::test]
    async fn type_into_textbox() {
        let page = login_page();
        let node = page
            .type_into(
                AxSelector::named("Email address").with_role(AriaRole::TextBox),
                "user@example.com",
            )
            .await
            .unwrap();
        assert_eq!(node.name.as_deref(), Some("Email address"));
    }

    #[tokio::test]
    async fn check_checkbox() {
        let page = login_page();
        let node = page
            .check(AxSelector::named("Remember me").with_role(AriaRole::CheckBox), true)
            .await
            .unwrap();
        assert_eq!(node.role, AriaRole::CheckBox);
    }

    #[tokio::test]
    async fn get_landmarks() {
        let page = login_page();
        let landmarks = page.landmarks().await.unwrap();
        assert!(landmarks.len() >= 3);
        assert!(landmarks.iter().any(|n| n.role == AriaRole::Main));
    }

    #[tokio::test]
    async fn get_headings() {
        let page = login_page();
        let headings = page.headings().await.unwrap();
        assert_eq!(headings.len(), 1);
        assert_eq!(headings[0].name.as_deref(), Some("Sign In"));
    }

    #[tokio::test]
    async fn snapshot_formatted() {
        let page = login_page();
        let formatted = page.snapshot_formatted().await.unwrap();
        assert!(formatted.contains("Login Page"));
        assert!(formatted.contains("[button]"));
    }

    #[tokio::test]
    async fn navigate_and_check_url() {
        let page = login_page();
        assert_eq!(page.url().await.unwrap(), "https://example.com/login");
        assert_eq!(page.title().await.unwrap(), "Login Page");
    }

    #[tokio::test]
    async fn wait_for_element_found_immediately() {
        let page = login_page();
        let result = page
            .wait_for(
                AxSelector::role(AriaRole::Button).with_name(TextMatch::Exact("Sign in".into())),
                Duration::from_secs(1),
            )
            .await
            .unwrap();
        assert!(!result.matches.is_empty());
    }

    #[tokio::test]
    async fn wait_for_nonexistent_times_out() {
        let page = login_page();
        let err = page
            .wait_for(
                AxSelector::role(AriaRole::Dialog),
                Duration::from_millis(200),
            )
            .await
            .unwrap_err();
        assert!(matches!(err, WebAxError::Timeout { .. }));
    }

    #[tokio::test]
    async fn click_disabled_element_fails() {
        use crate::model::node::{AxNode, NodeSource};
        use crate::model::state::AxState;
        use crate::model::tree::AxTree;
        use crate::model::value::NodeId;

        let tree = AxTree {
            root: AxNode::new(NodeId(0), AriaRole::Document, NodeSource::AccessibilityTree)
                .with_children(vec![
                    AxNode::new(NodeId(1), AriaRole::Button, NodeSource::AccessibilityTree)
                        .with_name("Disabled btn")
                        .with_state(AxState { disabled: true, ..Default::default() }),
                ]),
            url: None,
            title: None,
            timestamp: chrono::Utc::now(),
        };

        let page = Page::new(MockSession::new(tree));
        let err = page
            .click(AxSelector::role(AriaRole::Button))
            .await
            .unwrap_err();
        assert!(matches!(err, WebAxError::NotInteractable { .. }));
    }

    #[tokio::test]
    async fn state_returns_element_state() {
        let page = login_page();
        let state = page
            .state(AxSelector::named("Email address").with_role(AriaRole::TextBox))
            .await
            .unwrap();
        assert!(state.required);
        assert!(state.focusable);
    }
}
