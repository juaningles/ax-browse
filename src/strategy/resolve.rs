use std::time::Duration;

use async_trait::async_trait;
use serde::{Deserialize, Serialize};

use crate::error::Result;
use crate::model::node::{AxNode, NodeSource};
use crate::model::selector::AxSelector;
use crate::protocol::traits::BrowserSession;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Confidence {
    Approximate,
    Low,
    Medium,
    High,
}

impl std::fmt::Display for Confidence {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Confidence::High => write!(f, "high"),
            Confidence::Medium => write!(f, "medium"),
            Confidence::Low => write!(f, "low"),
            Confidence::Approximate => write!(f, "approximate"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveMethod {
    pub strategy: NodeSource,
    pub detail: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolveResult {
    pub matches: Vec<AxNode>,
    pub method: ResolveMethod,
    pub confidence: Confidence,
    #[serde(with = "duration_millis")]
    pub elapsed: Duration,
}

impl ResolveResult {
    pub fn first(&self) -> Option<&AxNode> {
        self.matches.first()
    }

    pub fn exactly_one(&self) -> std::result::Result<&AxNode, crate::error::WebAxError> {
        match self.matches.len() {
            0 => Err(crate::error::WebAxError::NoMatch {
                selector: String::new(),
            }),
            1 => Ok(&self.matches[0]),
            n => Err(crate::error::WebAxError::AmbiguousMatch { count: n }),
        }
    }
}

#[async_trait]
pub trait ResolveStrategy: Send + Sync {
    async fn resolve(
        &self,
        selector: &AxSelector,
        session: &dyn BrowserSession,
    ) -> Result<Option<ResolveResult>>;

    fn name(&self) -> &str;
}

mod duration_millis {
    use serde::{Deserialize, Deserializer, Serializer};
    use std::time::Duration;

    pub fn serialize<S: Serializer>(d: &Duration, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_u64(d.as_millis() as u64)
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Duration, D::Error> {
        let millis = u64::deserialize(d)?;
        Ok(Duration::from_millis(millis))
    }
}
