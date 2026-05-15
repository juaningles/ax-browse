use std::time::{Duration, Instant};

use crate::error::{Result, WebAxError};
use crate::model::selector::AxSelector;
use crate::protocol::traits::BrowserSession;
use crate::strategy::resolve::ResolveResult;
use crate::strategy::StrategyChain;

const DEFAULT_POLL_INTERVAL: Duration = Duration::from_millis(100);

pub async fn wait_for_element(
    chain: &StrategyChain,
    session: &dyn BrowserSession,
    selector: &AxSelector,
    timeout: Duration,
) -> Result<ResolveResult> {
    let start = Instant::now();

    loop {
        match chain.resolve(selector, session).await {
            Ok(result) if !result.matches.is_empty() => return Ok(result),
            Ok(_) | Err(WebAxError::NoMatch { .. }) => {}
            Err(e) => return Err(e),
        }

        if start.elapsed() >= timeout {
            return Err(WebAxError::Timeout {
                elapsed: start.elapsed(),
                condition: format!("element matching: {selector}"),
            });
        }

        tokio::time::sleep(DEFAULT_POLL_INTERVAL).await;
    }
}

pub async fn wait_for_idle(
    session: &dyn BrowserSession,
    timeout: Duration,
) -> Result<()> {
    let start = Instant::now();

    loop {
        let tree = session.accessibility().get_tree().await?;
        if !tree.root.state.busy {
            let any_busy = tree.iter().any(|n| n.state.busy);
            if !any_busy {
                return Ok(());
            }
        }

        if start.elapsed() >= timeout {
            return Err(WebAxError::Timeout {
                elapsed: start.elapsed(),
                condition: "page idle (no aria-busy elements)".into(),
            });
        }

        tokio::time::sleep(DEFAULT_POLL_INTERVAL).await;
    }
}
