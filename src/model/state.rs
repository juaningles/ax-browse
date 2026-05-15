use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct AxState {
    #[serde(default)]
    pub checked: Option<Tristate>,
    #[serde(default)]
    pub disabled: bool,
    #[serde(default)]
    pub expanded: Option<bool>,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub invalid: Option<String>,
    #[serde(default)]
    pub pressed: Option<Tristate>,
    #[serde(default)]
    pub read_only: bool,
    #[serde(default)]
    pub required: bool,
    #[serde(default)]
    pub selected: bool,
    #[serde(default)]
    pub busy: bool,
    #[serde(default)]
    pub live: Option<LiveRegion>,
    #[serde(default)]
    pub has_popup: Option<String>,
    #[serde(default)]
    pub level: Option<u32>,
    #[serde(default)]
    pub focusable: bool,
    #[serde(default)]
    pub focused: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tristate {
    True,
    False,
    Mixed,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LiveRegion {
    pub politeness: LivePoliteness,
    #[serde(default)]
    pub atomic: bool,
    #[serde(default)]
    pub relevant: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LivePoliteness {
    Off,
    Polite,
    Assertive,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_state_is_inert() {
        let s = AxState::default();
        assert!(!s.disabled);
        assert!(!s.hidden);
        assert!(!s.busy);
        assert!(!s.focusable);
        assert!(s.checked.is_none());
        assert!(s.expanded.is_none());
    }

    #[test]
    fn tristate_serde() {
        let t = Tristate::Mixed;
        let json = serde_json::to_string(&t).unwrap();
        assert_eq!(json, "\"mixed\"");
        let back: Tristate = serde_json::from_str(&json).unwrap();
        assert_eq!(back, Tristate::Mixed);
    }

    #[test]
    fn live_region_serde() {
        let lr = LiveRegion {
            politeness: LivePoliteness::Polite,
            atomic: true,
            relevant: vec!["additions".into(), "text".into()],
        };
        let json = serde_json::to_string(&lr).unwrap();
        let back: LiveRegion = serde_json::from_str(&json).unwrap();
        assert_eq!(back, lr);
    }
}
