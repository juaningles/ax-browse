pub mod ax_tree;
pub mod coordinate;
pub mod css_text;
pub mod resolve;
pub mod semantic_html;

use crate::error::{Result, WebAxError};
use crate::model::selector::AxSelector;
use crate::protocol::traits::BrowserSession;

use self::ax_tree::AxTreeStrategy;
use self::coordinate::CoordinateStrategy;
use self::css_text::CssTextStrategy;
use self::resolve::{ResolveResult, ResolveStrategy};
use self::semantic_html::SemanticHtmlStrategy;

pub struct StrategyChain {
    strategies: Vec<Box<dyn ResolveStrategy>>,
}

impl StrategyChain {
    pub fn accessibility_first() -> Self {
        Self {
            strategies: vec![
                Box::new(AxTreeStrategy),
                Box::new(SemanticHtmlStrategy),
                Box::new(CssTextStrategy),
                Box::new(CoordinateStrategy),
            ],
        }
    }

    pub fn accessibility_only() -> Self {
        Self {
            strategies: vec![Box::new(AxTreeStrategy)],
        }
    }

    pub fn custom(strategies: Vec<Box<dyn ResolveStrategy>>) -> Self {
        Self { strategies }
    }

    pub async fn resolve(
        &self,
        selector: &AxSelector,
        session: &dyn BrowserSession,
    ) -> Result<ResolveResult> {
        for strategy in &self.strategies {
            tracing::debug!(strategy = strategy.name(), %selector, "trying strategy");
            match strategy.resolve(selector, session).await? {
                Some(result) if !result.matches.is_empty() => {
                    tracing::info!(
                        strategy = strategy.name(),
                        matches = result.matches.len(),
                        confidence = %result.confidence,
                        "resolved"
                    );
                    return Ok(result);
                }
                _ => continue,
            }
        }
        Err(WebAxError::NoMatch {
            selector: selector.to_string(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::node::NodeSource;
    use crate::model::role::AriaRole;
    use crate::model::selector::TextMatch;
    use crate::model::value::NodeId;
    use crate::protocol::mock::{sample_login_tree, sample_poor_accessibility_tree, MockDomNode, MockSession};
    use crate::strategy::resolve::Confidence;

    #[tokio::test]
    async fn ax_tree_strategy_finds_button() {
        let session = MockSession::new(sample_login_tree());
        let chain = StrategyChain::accessibility_first();
        let sel = AxSelector::role(AriaRole::Button).with_name(TextMatch::Exact("Sign in".into()));
        let result = chain.resolve(&sel, &session).await.unwrap();
        assert_eq!(result.confidence, Confidence::High);
        assert_eq!(result.method.strategy, NodeSource::AccessibilityTree);
        assert_eq!(result.matches.len(), 1);
        assert_eq!(result.matches[0].name.as_deref(), Some("Sign in"));
    }

    #[tokio::test]
    async fn ax_tree_strategy_finds_textbox_by_name() {
        let session = MockSession::new(sample_login_tree());
        let chain = StrategyChain::accessibility_first();
        let sel = AxSelector::named("Email address").with_role(AriaRole::TextBox);
        let result = chain.resolve(&sel, &session).await.unwrap();
        assert_eq!(result.confidence, Confidence::High);
        assert_eq!(result.matches[0].role, AriaRole::TextBox);
    }

    #[tokio::test]
    async fn falls_back_to_css_when_ax_tree_empty() {
        let session = MockSession::new(sample_poor_accessibility_tree())
            .with_css_response("button.submit", vec![NodeId(10)])
            .with_dom_node(MockDomNode {
                node_id: NodeId(10),
                tag: "button".into(),
                attributes: {
                    let mut m = std::collections::BTreeMap::new();
                    m.insert("tagName".into(), "button".into());
                    m
                },
                text_content: "Submit".into(),
                outer_html: "<button class=\"submit\">Submit</button>".into(),
                bounds: None,
            });

        let chain = StrategyChain::accessibility_first();
        let sel = AxSelector::role(AriaRole::Button)
            .with_name(TextMatch::Exact("Submit".into()))
            .with_css("button.submit");

        let result = chain.resolve(&sel, &session).await.unwrap();
        assert_eq!(result.confidence, Confidence::Low);
        assert_eq!(result.method.strategy, NodeSource::CssText);
    }

    #[tokio::test]
    async fn no_match_returns_error() {
        let session = MockSession::new(sample_login_tree());
        let chain = StrategyChain::accessibility_first();
        let sel = AxSelector::role(AriaRole::Dialog);
        let err = chain.resolve(&sel, &session).await.unwrap_err();
        assert!(matches!(err, WebAxError::NoMatch { .. }));
    }

    #[tokio::test]
    async fn accessibility_only_skips_fallbacks() {
        let session = MockSession::new(sample_poor_accessibility_tree())
            .with_css_response("button", vec![NodeId(10)]);

        let chain = StrategyChain::accessibility_only();
        let sel = AxSelector::role(AriaRole::Button).with_css("button");
        let err = chain.resolve(&sel, &session).await.unwrap_err();
        assert!(matches!(err, WebAxError::NoMatch { .. }));
    }

    #[tokio::test]
    async fn finds_all_landmarks() {
        let session = MockSession::new(sample_login_tree());
        let chain = StrategyChain::accessibility_first();

        for role in [AriaRole::Banner, AriaRole::Main, AriaRole::ContentInfo] {
            let sel = AxSelector::role(role.clone());
            let result = chain.resolve(&sel, &session).await.unwrap();
            assert_eq!(result.confidence, Confidence::High);
            assert!(!result.matches.is_empty());
        }
    }
}
