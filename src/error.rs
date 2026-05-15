use std::time::Duration;

use thiserror::Error;

pub type Result<T, E = WebAxError> = std::result::Result<T, E>;

#[derive(Debug, Error)]
pub enum WebAxError {
    #[error("no element matched selector: {selector}")]
    NoMatch { selector: String },

    #[error("multiple elements matched but exactly one was expected ({count} found)")]
    AmbiguousMatch { count: usize },

    #[error("element is not interactable: {reason}")]
    NotInteractable { reason: String },

    #[error("timeout after {elapsed:?} waiting for: {condition}")]
    Timeout { elapsed: Duration, condition: String },

    #[error("browser protocol error: {0}")]
    Protocol(String),

    #[error("session closed")]
    SessionClosed,

    #[error("navigation failed: {url}: {reason}")]
    Navigation { url: String, reason: String },

    #[error("javascript evaluation error: {0}")]
    Evaluation(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),

    #[error(transparent)]
    Other(#[from] anyhow::Error),
}
