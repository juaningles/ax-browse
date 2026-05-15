use std::collections::BTreeMap;
use std::time::Instant;

use async_trait::async_trait;

use crate::error::Result;
use crate::model::node::{AxNode, NodeSource};
use crate::model::role::AriaRole;
use crate::model::selector::AxSelector;
use crate::model::state::AxState;
use crate::protocol::traits::BrowserSession;

use super::resolve::{Confidence, ResolveMethod, ResolveResult, ResolveStrategy};

pub struct SemanticHtmlStrategy;

fn role_to_css_selectors(role: &AriaRole) -> Vec<&'static str> {
    match role {
        AriaRole::Button => vec!["button", "[role=\"button\"]", "input[type=\"submit\"]", "input[type=\"button\"]"],
        AriaRole::Link => vec!["a[href]", "[role=\"link\"]"],
        AriaRole::TextBox => vec!["input[type=\"text\"]", "input[type=\"email\"]", "input[type=\"password\"]", "input[type=\"search\"]", "input[type=\"tel\"]", "input[type=\"url\"]", "input:not([type])", "textarea", "[role=\"textbox\"]"],
        AriaRole::CheckBox => vec!["input[type=\"checkbox\"]", "[role=\"checkbox\"]"],
        AriaRole::Radio => vec!["input[type=\"radio\"]", "[role=\"radio\"]"],
        AriaRole::ComboBox => vec!["select", "[role=\"combobox\"]"],
        AriaRole::ListBox => vec!["select[multiple]", "[role=\"listbox\"]"],
        AriaRole::Heading => vec!["h1", "h2", "h3", "h4", "h5", "h6", "[role=\"heading\"]"],
        AriaRole::Img => vec!["img", "[role=\"img\"]", "svg"],
        AriaRole::Navigation => vec!["nav", "[role=\"navigation\"]"],
        AriaRole::Main => vec!["main", "[role=\"main\"]"],
        AriaRole::Banner => vec!["header", "[role=\"banner\"]"],
        AriaRole::ContentInfo => vec!["footer", "[role=\"contentinfo\"]"],
        AriaRole::Form => vec!["form", "[role=\"form\"]"],
        AriaRole::Search => vec!["[role=\"search\"]", "search"],
        AriaRole::Region => vec!["section[aria-label]", "section[aria-labelledby]", "[role=\"region\"]"],
        AriaRole::Complementary => vec!["aside", "[role=\"complementary\"]"],
        AriaRole::List => vec!["ul", "ol", "[role=\"list\"]"],
        AriaRole::ListItem => vec!["li", "[role=\"listitem\"]"],
        AriaRole::Table => vec!["table", "[role=\"table\"]"],
        AriaRole::Row => vec!["tr", "[role=\"row\"]"],
        AriaRole::Cell => vec!["td", "[role=\"cell\"]"],
        AriaRole::ColumnHeader => vec!["th", "[role=\"columnheader\"]"],
        AriaRole::Dialog => vec!["dialog", "[role=\"dialog\"]"],
        AriaRole::AlertDialog => vec!["[role=\"alertdialog\"]"],
        AriaRole::Alert => vec!["[role=\"alert\"]"],
        AriaRole::Status => vec!["[role=\"status\"]"],
        AriaRole::Tab => vec!["[role=\"tab\"]"],
        AriaRole::TabList => vec!["[role=\"tablist\"]"],
        AriaRole::TabPanel => vec!["[role=\"tabpanel\"]"],
        AriaRole::Menu => vec!["[role=\"menu\"]"],
        AriaRole::MenuBar => vec!["[role=\"menubar\"]"],
        AriaRole::MenuItem => vec!["[role=\"menuitem\"]"],
        AriaRole::Tree => vec!["[role=\"tree\"]"],
        AriaRole::TreeItem => vec!["[role=\"treeitem\"]"],
        AriaRole::Slider => vec!["input[type=\"range\"]", "[role=\"slider\"]"],
        AriaRole::SpinButton => vec!["input[type=\"number\"]", "[role=\"spinbutton\"]"],
        AriaRole::ProgressBar => vec!["progress", "[role=\"progressbar\"]"],
        AriaRole::Switch => vec!["[role=\"switch\"]"],
        AriaRole::Toolbar => vec!["[role=\"toolbar\"]"],
        _ => vec![],
    }
}

#[async_trait]
impl ResolveStrategy for SemanticHtmlStrategy {
    async fn resolve(
        &self,
        selector: &AxSelector,
        session: &dyn BrowserSession,
    ) -> Result<Option<ResolveResult>> {
        let role = match &selector.role {
            Some(r) => r,
            None => return Ok(None),
        };

        let css_selectors = role_to_css_selectors(role);
        if css_selectors.is_empty() {
            return Ok(None);
        }

        let start = Instant::now();
        let combined = css_selectors.join(", ");
        let node_ids = session.dom().query_selector(&combined).await?;

        if node_ids.is_empty() {
            return Ok(None);
        }

        let mut matches = Vec::new();
        for nid in node_ids {
            let attrs = session.dom().attributes(nid).await.unwrap_or_default();
            let text = session.dom().text_content(nid).await.unwrap_or_default();
            let bounds = session.dom().bounding_box(nid).await.unwrap_or(None);

            let name = accessible_name_from_attrs(&attrs, &text);

            if let Some(name_match) = &selector.name {
                match &name {
                    Some(n) if name_match.matches(n) => {}
                    _ => continue,
                }
            }

            let tag = attrs.get("tagName").or(attrs.get("tag")).cloned();

            let node = AxNode {
                id: nid,
                role: role.clone(),
                name,
                description: attrs.get("aria-describedby").cloned(),
                value: None,
                state: state_from_attrs(&attrs),
                tag,
                attributes: attrs,
                bounds,
                children: Vec::new(),
                source: NodeSource::SemanticHtml,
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
                strategy: NodeSource::SemanticHtml,
                detail: format!("semantic CSS: {combined}"),
            },
            confidence: Confidence::Medium,
            elapsed: start.elapsed(),
        }))
    }

    fn name(&self) -> &str {
        "semantic-html"
    }
}

fn accessible_name_from_attrs(attrs: &BTreeMap<String, String>, text_content: &str) -> Option<String> {
    if let Some(label) = attrs.get("aria-label") {
        if !label.is_empty() {
            return Some(label.clone());
        }
    }
    if let Some(alt) = attrs.get("alt") {
        if !alt.is_empty() {
            return Some(alt.clone());
        }
    }
    if let Some(title) = attrs.get("title") {
        if !title.is_empty() {
            return Some(title.clone());
        }
    }
    if let Some(placeholder) = attrs.get("placeholder") {
        if !placeholder.is_empty() {
            return Some(placeholder.clone());
        }
    }
    if !text_content.trim().is_empty() {
        return Some(text_content.trim().to_string());
    }
    None
}

fn state_from_attrs(attrs: &BTreeMap<String, String>) -> AxState {
    let mut state = AxState::default();

    if attrs.get("disabled").is_some() || attrs.get("aria-disabled") == Some(&"true".to_string()) {
        state.disabled = true;
    }
    if attrs.get("aria-hidden") == Some(&"true".to_string()) {
        state.hidden = true;
    }
    if let Some(expanded) = attrs.get("aria-expanded") {
        state.expanded = Some(expanded == "true");
    }
    if let Some(checked) = attrs.get("aria-checked") {
        state.checked = Some(match checked.as_str() {
            "true" => crate::model::state::Tristate::True,
            "mixed" => crate::model::state::Tristate::Mixed,
            _ => crate::model::state::Tristate::False,
        });
    }
    if attrs.get("aria-required") == Some(&"true".to_string()) || attrs.get("required").is_some() {
        state.required = true;
    }
    if let Some(busy) = attrs.get("aria-busy") {
        state.busy = busy == "true";
    }

    state
}
