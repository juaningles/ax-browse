use std::time::Instant;

use async_trait::async_trait;

use crate::error::Result;
use crate::model::node::NodeSource;
use crate::model::selector::AxSelector;
use crate::protocol::traits::BrowserSession;

use super::resolve::{Confidence, ResolveMethod, ResolveResult, ResolveStrategy};

pub struct AxTreeStrategy;

#[async_trait]
impl ResolveStrategy for AxTreeStrategy {
    async fn resolve(
        &self,
        selector: &AxSelector,
        session: &dyn BrowserSession,
    ) -> Result<Option<ResolveResult>> {
        if !selector.has_accessibility_criteria() {
            return Ok(None);
        }

        let start = Instant::now();
        let tree = session.accessibility().get_tree().await?;
        let matches: Vec<_> = tree.query(selector).into_iter().cloned().collect();

        if matches.is_empty() {
            return Ok(None);
        }

        let detail = describe_match(selector);

        Ok(Some(ResolveResult {
            matches,
            method: ResolveMethod {
                strategy: NodeSource::AccessibilityTree,
                detail,
            },
            confidence: Confidence::High,
            elapsed: start.elapsed(),
        }))
    }

    fn name(&self) -> &str {
        "accessibility-tree"
    }
}

fn describe_match(selector: &AxSelector) -> String {
    let mut parts = Vec::new();
    if let Some(role) = &selector.role {
        parts.push(format!("role={role}"));
    }
    if selector.name.is_some() {
        parts.push("name match".into());
    }
    if selector.state.is_some() {
        parts.push("state filter".into());
    }
    if parts.is_empty() {
        "ax tree query".into()
    } else {
        parts.join(" + ")
    }
}
