use std::time::Duration;

use ax_browse::protocol::mock::{sample_login_tree, sample_poor_accessibility_tree, MockSession};
use ax_browse::strategy::{resolve::Confidence, StrategyChain};
use ax_browse::{AriaRole, AxSelector, AxTree, TextMatch};

fn stable_tree(mut tree: AxTree) -> AxTree {
    tree.timestamp = chrono::DateTime::UNIX_EPOCH;
    tree
}

#[test]
fn snapshot_login_tree_yaml() {
    let tree = stable_tree(sample_login_tree());
    insta::assert_yaml_snapshot!(tree);
}

#[test]
fn snapshot_poor_accessibility_tree_yaml() {
    let tree = stable_tree(sample_poor_accessibility_tree());
    insta::assert_yaml_snapshot!(tree);
}

#[tokio::test]
async fn snapshot_resolve_result_ax_tree_strategy() {
    let session = MockSession::new(sample_login_tree());
    let chain = StrategyChain::accessibility_first();
    let sel = AxSelector::role(AriaRole::Button)
        .with_name(TextMatch::Exact("Sign in".into()));

    let mut result = chain.resolve(&sel, &session).await.unwrap();
    result.elapsed = Duration::ZERO;

    assert_eq!(result.confidence, Confidence::High);
    insta::assert_yaml_snapshot!(result);
}

#[tokio::test]
async fn snapshot_resolve_result_css_fallback() {
    use ax_browse::protocol::mock::MockDomNode;
    use ax_browse::NodeId;

    let session = MockSession::new(sample_poor_accessibility_tree())
        .with_css_response("button.submit", vec![NodeId(10)])
        .with_dom_node(MockDomNode {
            node_id: NodeId(10),
            tag: "button".into(),
            attributes: {
                let mut m = std::collections::BTreeMap::new();
                m.insert("class".into(), "submit".into());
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

    let mut result = chain.resolve(&sel, &session).await.unwrap();
    result.elapsed = Duration::ZERO;

    assert_eq!(result.confidence, Confidence::Low);
    insta::assert_yaml_snapshot!(result);
}
