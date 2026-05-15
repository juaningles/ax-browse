use serde::{Deserialize, Serialize};

use super::role::AriaRole;
use super::state::Tristate;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TextMatch {
    Exact(String),
    Contains(String),
    Regex(String),
}

impl TextMatch {
    pub fn matches(&self, haystack: &str) -> bool {
        match self {
            TextMatch::Exact(s) => haystack == s,
            TextMatch::Contains(s) => haystack.contains(s.as_str()),
            TextMatch::Regex(pattern) => {
                regex::Regex::new(pattern)
                    .map(|re| re.is_match(haystack))
                    .unwrap_or(false)
            }
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StateFilter {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub checked: Option<Tristate>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub expanded: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub disabled: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub focusable: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hidden: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub selected: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub busy: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
}

impl StateFilter {
    pub fn matches(&self, state: &super::state::AxState) -> bool {
        if let Some(checked) = &self.checked {
            match &state.checked {
                Some(c) if c == checked => {}
                _ => return false,
            }
        }
        if let Some(expanded) = self.expanded {
            if state.expanded != Some(expanded) {
                return false;
            }
        }
        if let Some(disabled) = self.disabled {
            if state.disabled != disabled {
                return false;
            }
        }
        if let Some(focusable) = self.focusable {
            if state.focusable != focusable {
                return false;
            }
        }
        if let Some(hidden) = self.hidden {
            if state.hidden != hidden {
                return false;
            }
        }
        if let Some(selected) = self.selected {
            if state.selected != selected {
                return false;
            }
        }
        if let Some(busy) = self.busy {
            if state.busy != busy {
                return false;
            }
        }
        if let Some(required) = self.required {
            if state.required != required {
                return false;
            }
        }
        true
    }
}

/// Describes what element(s) to find. Multiple criteria are ANDed.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AxSelector {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub role: Option<AriaRole>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<TextMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<TextMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<StateFilter>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub css: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub xpath: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<TextMatch>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub attribute: Option<(String, TextMatch)>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
}

impl AxSelector {
    pub fn role(role: AriaRole) -> Self {
        Self { role: Some(role), ..Default::default() }
    }

    pub fn named(name: impl Into<String>) -> Self {
        Self {
            name: Some(TextMatch::Exact(name.into())),
            ..Default::default()
        }
    }

    pub fn css(selector: impl Into<String>) -> Self {
        Self { css: Some(selector.into()), ..Default::default() }
    }

    pub fn xpath(expr: impl Into<String>) -> Self {
        Self { xpath: Some(expr.into()), ..Default::default() }
    }

    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: Some(TextMatch::Contains(text.into())),
            ..Default::default()
        }
    }

    pub fn with_role(mut self, role: AriaRole) -> Self {
        self.role = Some(role);
        self
    }

    pub fn with_name(mut self, name: TextMatch) -> Self {
        self.name = Some(name);
        self
    }

    pub fn with_name_containing(mut self, name: impl Into<String>) -> Self {
        self.name = Some(TextMatch::Contains(name.into()));
        self
    }

    pub fn with_text(mut self, text: TextMatch) -> Self {
        self.text = Some(text);
        self
    }

    pub fn with_state(mut self, state: StateFilter) -> Self {
        self.state = Some(state);
        self
    }

    pub fn with_css(mut self, css: impl Into<String>) -> Self {
        self.css = Some(css.into());
        self
    }

    pub fn with_tag(mut self, tag: impl Into<String>) -> Self {
        self.tag = Some(tag.into());
        self
    }

    pub fn first(mut self) -> Self {
        self.limit = Some(1);
        self
    }

    pub fn has_accessibility_criteria(&self) -> bool {
        self.role.is_some() || self.name.is_some() || self.description.is_some() || self.state.is_some()
    }

    pub fn has_dom_criteria(&self) -> bool {
        self.css.is_some() || self.xpath.is_some() || self.text.is_some() || self.tag.is_some() || self.attribute.is_some()
    }
}

impl std::fmt::Display for AxSelector {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts = Vec::new();
        if let Some(role) = &self.role {
            parts.push(format!("role={role}"));
        }
        if let Some(name) = &self.name {
            parts.push(format!("name={name:?}"));
        }
        if let Some(css) = &self.css {
            parts.push(format!("css={css}"));
        }
        if let Some(text) = &self.text {
            parts.push(format!("text={text:?}"));
        }
        if parts.is_empty() {
            write!(f, "<empty selector>")
        } else {
            write!(f, "{}", parts.join(", "))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_match_exact() {
        let m = TextMatch::Exact("Submit".into());
        assert!(m.matches("Submit"));
        assert!(!m.matches("submit"));
        assert!(!m.matches("Submit form"));
    }

    #[test]
    fn text_match_contains() {
        let m = TextMatch::Contains("mit".into());
        assert!(m.matches("Submit"));
        assert!(!m.matches("Cancel"));
    }

    #[test]
    fn text_match_regex() {
        let m = TextMatch::Regex(r"^Sub\w+$".into());
        assert!(m.matches("Submit"));
        assert!(!m.matches("Cancel"));
    }

    #[test]
    fn selector_builder() {
        let sel = AxSelector::role(AriaRole::Button)
            .with_name(TextMatch::Exact("Submit".into()))
            .with_css("button.primary")
            .first();
        assert_eq!(sel.role, Some(AriaRole::Button));
        assert!(sel.has_accessibility_criteria());
        assert!(sel.has_dom_criteria());
        assert_eq!(sel.limit, Some(1));
    }

    #[test]
    fn selector_display() {
        let sel = AxSelector::role(AriaRole::Button).with_css("button.primary");
        let display = sel.to_string();
        assert!(display.contains("role=button"));
        assert!(display.contains("css=button.primary"));
    }

    #[test]
    fn state_filter_matches() {
        let filter = StateFilter {
            disabled: Some(true),
            ..Default::default()
        };
        let mut state = super::super::state::AxState::default();
        assert!(!filter.matches(&state));
        state.disabled = true;
        assert!(filter.matches(&state));
    }
}
