use async_trait::async_trait;

use crate::error::Result;
use crate::model::selector::AxSelector;
use crate::protocol::traits::BrowserSession;

use super::resolve::{ResolveResult, ResolveStrategy};

pub struct CoordinateStrategy;

#[async_trait]
impl ResolveStrategy for CoordinateStrategy {
    async fn resolve(
        &self,
        _selector: &AxSelector,
        _session: &dyn BrowserSession,
    ) -> Result<Option<ResolveResult>> {
        // Phase 2: vision-model-based element detection
        Ok(None)
    }

    fn name(&self) -> &str {
        "coordinate"
    }
}
