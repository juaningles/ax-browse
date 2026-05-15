# ax-browse

**Accessibility-first web page interaction library for AI agents.**

ax-browse makes the browser's accessibility tree (ARIA/WCAG) the primary interface for discovering and interacting with web elements. When accessibility info is insufficient, it falls back through semantic HTML, CSS selectors, and text matching — in a defined priority order with confidence reporting.

## Why

AI agents that interact with web pages typically rely on brittle CSS selectors or expensive vision models. Meanwhile, web accessibility standards already provide a structured, semantic, machine-readable description of every page — the same tree that screen readers use. ax-browse treats that tree as a first-class API.

## Strategy Chain

Every element lookup goes through a priority-ordered strategy chain:

| Priority | Strategy | Confidence | Method |
|----------|----------|------------|--------|
| 1 | **Accessibility Tree** | High | Queries ARIA roles, names, states, descriptions directly |
| 2 | **Semantic HTML** | Medium | Maps roles to native HTML elements (`Button` → `<button>`, `[role="button"]`) |
| 3 | **CSS / Text** | Low | Falls back to explicit CSS selectors, XPath, or text content matching |
| 4 | **Coordinate** | Approximate | Stub for future vision-model-based detection |

The first strategy that finds a match wins. Every result reports which strategy was used and its confidence level, so callers can make informed decisions.

## Quick Example

```rust
use ax_browse::{Page, AxSelector, AriaRole, TextMatch};

// Wrap any BrowserSession implementation (CDP, WebDriver, mock)
let page = Page::new(session);

// Find by accessible name + role (uses accessibility tree first)
let email = page.find_one(
    AxSelector::named("Email address").with_role(AriaRole::TextBox)
).await?;

// Type into it
page.type_into(
    AxSelector::named("Email address").with_role(AriaRole::TextBox),
    "user@example.com"
).await?;

// Click a button
page.click(
    AxSelector::role(AriaRole::Button)
        .with_name(TextMatch::Exact("Sign in".into()))
).await?;

// Get a full accessibility snapshot
let snapshot = page.snapshot_formatted().await?;
println!("{snapshot}");

// Fallback: include CSS selector for poorly accessible pages
let node = page.find_one(
    AxSelector::role(AriaRole::Button)
        .with_name(TextMatch::Contains("Submit".into()))
        .with_css("button.submit")  // used only if AX tree misses
).await?;
```

## Architecture

```
ax-browse/src/
├── model/          Core types: AxNode, AriaRole, AxState, AxSelector, AxTree
├── protocol/       Browser abstraction traits + MockSession for testing
├── strategy/       4-tier strategy chain with ResolveStrategy trait
├── page.rs         High-level Page API (find, click, type, wait, snapshot)
├── interaction.rs  Action execution with interactability checks
├── wait.rs         Polling waits for elements and idle state
└── snapshot.rs     Accessibility tree formatting
```

**Protocol traits** (`BrowserSession`, `AccessibilityProvider`, `DomProvider`, `InputProvider`) decouple the library from any specific browser protocol. The first real implementation will use CDP via `chromiumoxide` (feature-gated); WebDriver BiDi or other protocols can slot in via the same traits.

## Key Types

- **`Page`** — Main entry point. Wraps a `BrowserSession` with the strategy chain.
- **`AxSelector`** — Describes what to find. Builder pattern, multiple criteria ANDed.
- **`AxNode`** — Unified element representation (role, name, state, bounds, children).
- **`AriaRole`** — Full WAI-ARIA 1.2 role enum.
- **`AxTree`** — Complete page accessibility tree with query and traversal.
- **`ResolveResult`** — Match result with confidence level and strategy provenance.
- **`StrategyChain`** — Configurable fallback chain (`accessibility_first()`, `accessibility_only()`, or custom).

## Status

**Phase 1 — Complete (uncompiled).** All types, strategy chain, Page API, and mock-based tests are written. Needs `cargo build` + `cargo test` in a Rust environment.

See [PLAN.md](PLAN.md) for the full design document and [TO_DO.md](TO_DO.md) for remaining tasks.

## Building

Requires Rust 1.80+. No external browser needed for Phase 1 (all tests use `MockSession`).

```bash
cargo build
cargo clippy
cargo test
```

## License

MIT OR Apache-2.0
