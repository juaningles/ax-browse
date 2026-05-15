pub mod error;
pub mod model;
pub mod protocol;
pub mod strategy;

mod interaction;
mod page;
mod snapshot;
mod wait;

#[cfg(feature = "mcp")]
pub mod mcp;

pub use error::{Result, WebAxError};
pub use model::{
    node::{AxNode, NodeSource},
    role::AriaRole,
    selector::{AxSelector, StateFilter, TextMatch},
    state::{AxState, LivePoliteness, LiveRegion, Tristate},
    tree::AxTree,
    value::{AxValue, NodeId, Rect},
};
pub use page::Page;
pub use protocol::traits::{AccessibilityProvider, BrowserSession, DomProvider, InputProvider};

#[cfg(feature = "cdp")]
pub use protocol::cdp::{new_session, CdpLauncher, CdpSession};
pub use strategy::{
    resolve::{Confidence, ResolveMethod, ResolveResult},
    StrategyChain,
};
