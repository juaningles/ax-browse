use std::time::Instant;

use async_trait::async_trait;

use crate::error::Result;
use crate::model::node::{AxNode, NodeSource};
use crate::model::role::AriaRole;
use crate::model::selector::AxSelector;
use crate::model::state::AxState;
use crate::protocol::traits::BrowserSession;

use super::resolve::{Confidence, ResolveMethod, ResolveResult, ResolveStrategy};

pub struct CssTextStrategy;

#[async_trait]
impl ResolveStrategy for CssTextStrategy {
    async fn resolve(
        &self,
        selector: &AxSelector,
        session: &dyn BrowserSession,
    ) -> Result<Option<ResolveResult>> {
        if !selector.has_dom_criteria() {
            return Ok(None);
        }

        let start = Instant::now();
        let mut all_node_ids = Vec::new();
        let mut detail_parts = Vec::new();

        if let Some(css) = &selector.css {
            let ids = session.dom().query_selector(css).await?;
            detail_parts.push(format!("css: {css}"));
            all_node_ids.extend(ids);
        }

        if let Some(xpath) = &selector.xpath {
            let ids = session.dom().query_xpath(xpath).await?;
            detail_parts.push(format!("xpath: {xpath}"));
            all_node_ids.extend(ids);
        }

        if let Some(text_match) = &selector.text {
            let search_text = match text_match {
                crate::model::selector::TextMatch::Exact(s) => s.clone(),
                crate::model::selector::TextMatch::Contains(s) => s.clone(),
                crate::model::selector::TextMatch::Regex(s) => s.clone(),
            };
            let exact = matches!(text_match, crate::model::selector::TextMatch::Exact(_));
            let ids = session.dom().find_by_text(&search_text, exact).await?;
            detail_parts.push(format!("text: {search_text}"));
            all_node_ids.extend(ids);
        }

        all_node_ids.sort_by_key(|id| id.0);
        all_node_ids.dedup_by_key(|id| id.0);

        if all_node_ids.is_empty() {
            return Ok(None);
        }

        let mut matches = Vec::new();
        for nid in all_node_ids {
            let attrs = session.dom().attributes(nid).await.unwrap_or_default();
            let text = session.dom().text_content(nid).await.unwrap_or_default();
            let bounds = session.dom().bounding_box(nid).await.unwrap_or(None);

            let tag = attrs.get("tagName").or(attrs.get("tag")).cloned();
            let role = infer_role_from_tag(tag.as_deref());

            let node = AxNode {
                id: nid,
                role,
                name: if text.trim().is_empty() { None } else { Some(text.trim().to_string()) },
                description: None,
                value: None,
                state: AxState::default(),
                tag,
                attributes: attrs,
                bounds,
                children: Vec::new(),
                source: NodeSource::CssText,
            };

            matches.push(node);

            if let Some(limit) = selector.limit {
                if matches.len() >= limit {
                    break;
                }
            }
        }

        if matches.is_empty() {
            return Ok(None);
        }

        Ok(Some(ResolveResult {
            matches,
            method: ResolveMethod {
                strategy: NodeSource::CssText,
                detail: detail_parts.join(", "),
            },
            confidence: Confidence::Low,
            elapsed: start.elapsed(),
        }))
    }

    fn name(&self) -> &str {
        "css-text"
    }
}

fn infer_role_from_tag(tag: Option<&str>) -> AriaRole {
    match tag {
        Some("button") | Some("BUTTON") => AriaRole::Button,
        Some("a") | Some("A") => AriaRole::Link,
        Some("input") | Some("INPUT") => AriaRole::TextBox,
        Some("textarea") | Some("TEXTAREA") => AriaRole::TextBox,
        Some("select") | Some("SELECT") => AriaRole::ComboBox,
        Some("img") | Some("IMG") => AriaRole::Img,
        Some("nav") | Some("NAV") => AriaRole::Navigation,
        Some("main") | Some("MAIN") => AriaRole::Main,
        Some("header") | Some("HEADER") => AriaRole::Banner,
        Some("footer") | Some("FOOTER") => AriaRole::ContentInfo,
        Some("form") | Some("FORM") => AriaRole::Form,
        Some("table") | Some("TABLE") => AriaRole::Table,
        Some("ul") | Some("UL") | Some("ol") | Some("OL") => AriaRole::List,
        Some("li") | Some("LI") => AriaRole::ListItem,
        Some("h1") | Some("H1") | Some("h2") | Some("H2") | Some("h3") | Some("H3")
        | Some("h4") | Some("H4") | Some("h5") | Some("H5") | Some("h6") | Some("H6") => {
            AriaRole::Heading
        }
        Some("dialog") | Some("DIALOG") => AriaRole::Dialog,
        _ => AriaRole::Generic,
    }
}
