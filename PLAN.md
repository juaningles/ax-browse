# `ax-browse` — Accessibility-First Web Interaction Library

## Context

AI agents interacting with web pages today rely on brittle CSS selectors, XPath, or expensive vision models. Meanwhile, web accessibility (ARIA/WCAG) already provides a structured, semantic, machine-readable description of page content — the accessibility tree. This library makes the accessibility tree the **primary** interface for discovering and interacting with web elements, falling back to DOM/CSS/text methods only when accessibility info is insufficient.

**Goal:** A standalone Rust crate that serves as the core library for later integration into MCPs, CLI skills, and agent frameworks. Phase 1 delivers the complete type system, strategy chain, and Page API — tested entirely with mock browser sessions, no real browser required.

---

## Crate Identity

- **Name:** `ax-browse`
- **Standalone repo** (not inside the catmyfiles workspace)
- **No dependency on `cmf-core`** — fully independent
- **Same Rust conventions:** edition 2021, MSRV 1.80, async-trait, thiserror, serde, tracing, tokio

---

## Module Layout

```
ax-browse/
  Cargo.toml
  src/
    lib.rs                  # Public API re-exports
    error.rs                # WebAxError enum

    model/
      mod.rs
      node.rs               # AxNode — unified element representation
      role.rs               # AriaRole enum (WAI-ARIA 1.2 roles)
      state.rs              # AxState, Tristate, LiveRegion
      tree.rs               # AxTree — full page tree + query/traversal
      selector.rs           # AxSelector — caller's element query + builder
      value.rs              # AxValue, Rect, NodeId

    strategy/
      mod.rs                # StrategyChain orchestrator
      resolve.rs            # ResolveResult, Confidence, ResolveMethod
      ax_tree.rs            # Strategy 1: accessibility tree query
      semantic_html.rs      # Strategy 2: role-to-semantic-element inference
      css_text.rs           # Strategy 3: CSS/XPath/text fallback
      coordinate.rs         # Strategy 4: stub for future vision methods

    protocol/
      mod.rs
      traits.rs             # BrowserSession, AccessibilityProvider, DomProvider, InputProvider
      mock.rs               # MockSession for testing (pub behind cfg(test) or feature)

    page.rs                 # Page — main high-level entry point
    interaction.rs          # Click, type, select, check actions
    wait.rs                 # Wait conditions (busy, live regions, element presence)
    snapshot.rs             # Full-page accessibility snapshot
```

---

## Core Types

### `AxNode` — Unified Element Representation
Every element the library returns is an `AxNode`, regardless of which strategy found it:

| Field | Type | Purpose |
|-------|------|---------|
| `id` | `NodeId(i64)` | Protocol-agnostic node identity |
| `role` | `AriaRole` | ARIA role (explicit or inferred) |
| `name` | `Option<String>` | Accessible name |
| `description` | `Option<String>` | Accessible description |
| `value` | `Option<AxValue>` | Current value (text/number/bool) |
| `state` | `AxState` | Checked, expanded, disabled, busy, etc. |
| `tag` | `Option<String>` | DOM tag name |
| `attributes` | `BTreeMap<String, String>` | Relevant DOM attributes |
| `bounds` | `Option<Rect>` | Bounding box in page coords |
| `children` | `Vec<AxNode>` | Tree children |
| `source` | `NodeSource` | Which strategy resolved this node |

### `AriaRole` — WAI-ARIA 1.2 Roles
Non-exhaustive enum covering document structure, widget, and landmark roles. Includes `Unknown(String)` variant for custom roles. Serde-serializes to kebab-case.

### `AxState` — State Flags
Struct with `Option` fields for every ARIA state property: `checked` (Tristate), `expanded`, `disabled`, `hidden`, `invalid`, `pressed`, `read_only`, `required`, `selected`, `busy`, `live` (LiveRegion), `focusable`, `focused`, `level`.

### `AxSelector` — Element Query
Callers describe what to find. Multiple criteria are ANDed. Builder pattern for ergonomics:

```rust
// Accessibility-first: by role + name
AxSelector::role(AriaRole::Button).with_name(TextMatch::Exact("Submit".into()))

// Fallback-friendly: includes CSS in case AX tree doesn't match
AxSelector::named("Email").with_role(AriaRole::TextBox).with_css("input#email")

// Direct CSS (skips to strategy 3)
AxSelector::css("div.modal button.confirm")
```

Fields: `role`, `name` (TextMatch), `description` (TextMatch), `state` (StateFilter), `css`, `xpath`, `text` (TextMatch), `tag`, `attribute`, `limit`.

---

## Strategy Chain

**Priority order — first match wins:**

| # | Strategy | Confidence | What it does |
|---|----------|------------|-------------|
| 1 | `AxTreeStrategy` | `High` | Queries `AccessibilityProvider::get_tree()`, walks tree matching role/name/description/state |
| 2 | `SemanticHtmlStrategy` | `Medium` | Maps requested role to semantic HTML selectors (`Button` -> `button, [role="button"], input[type="submit"]`), queries DOM, builds AxNode from attributes |
| 3 | `CssTextStrategy` | `Low` | Uses caller's explicit `css`/`xpath`/`text` fields directly via DomProvider |
| 4 | `CoordinateStrategy` | `Approximate` | Stub — returns `Ok(None)` in Phase 1. Future: vision model element detection |

### `ResolveResult`
Every resolution returns: `matches: Vec<AxNode>`, `method: ResolveMethod` (strategy name + detail string), `confidence: Confidence`, `elapsed: Duration`.

### `StrategyChain` Orchestrator
```rust
impl StrategyChain {
    pub fn accessibility_first() -> Self;           // Default: all 4 strategies
    pub fn accessibility_only() -> Self;            // Only strategy 1
    pub fn custom(strategies: Vec<Box<dyn ResolveStrategy>>) -> Self;

    pub async fn resolve(&self, selector: &AxSelector, session: &dyn BrowserSession)
        -> Result<ResolveResult>;
}
```

---

## Protocol Abstraction

Four traits that decouple the library from any specific browser protocol:

### `BrowserSession` (top-level)
- `fn accessibility(&self) -> &dyn AccessibilityProvider`
- `fn dom(&self) -> &dyn DomProvider`
- `fn input(&self) -> &dyn InputProvider`
- `async fn navigate(&self, url: &str) -> Result<()>`
- `async fn url(&self) -> Result<String>`
- `async fn title(&self) -> Result<String>`
- `async fn evaluate(&self, js: &str) -> Result<serde_json::Value>`
- `async fn close(&self) -> Result<()>`

### `AccessibilityProvider`
- `async fn get_tree(&self) -> Result<AxTree>` — full page AX tree
- `async fn query_tree(&self, name: Option<&str>, role: Option<&str>) -> Result<Vec<AxNode>>` — filtered query
- `async fn get_node(&self, id: NodeId) -> Result<AxNode>` — single node

### `DomProvider`
- `query_selector`, `query_xpath`, `outer_html`, `attributes`, `text_content`, `bounding_box`, `find_by_text`, `focus`, `scroll_into_view`

### `InputProvider`
- `click`, `type_text`, `press_key`, `select_option`, `set_checked`, `click_at`

**CDP will be the first implementation** (Phase 2, via `chromiumoxide`), feature-gated behind `cdp`. The traits ensure a lighter custom CDP client or WebDriver BiDi implementation can slot in later.

---

## Page API (High-Level Entry Point)

```rust
pub struct Page {
    session: Box<dyn BrowserSession>,
    chain: StrategyChain,
}
```

| Category | Methods |
|----------|---------|
| **Discovery** | `find(selector)`, `find_one(selector)`, `snapshot()`, `landmarks()`, `headings()` |
| **Interaction** | `click(selector)`, `type_into(selector, text)`, `select(selector, value)`, `check(selector, checked)` |
| **State** | `state(selector) -> AxState` |
| **Waiting** | `wait_for(selector, timeout)`, `wait_for_idle(timeout)`, `wait_for_announcement(predicate, timeout)` |
| **Navigation** | `navigate(url)`, `url()`, `title()` |

Every interaction method: resolves via strategy chain -> logs method + confidence -> executes action via InputProvider -> returns the resolved AxNode.

---

## Error Type

```rust
pub enum WebAxError {
    NoMatch { selector: String },
    AmbiguousMatch { count: usize },
    NotInteractable { reason: String },
    Timeout { elapsed: Duration, condition: String },
    Protocol(String),
    SessionClosed,
    Navigation { url: String, reason: String },
    Evaluation(String),
    Io(std::io::Error),
    Other(anyhow::Error),
}
```

---

## Dependencies (Cargo.toml)

```toml
[dependencies]
anyhow      = "1"
thiserror   = "1"
async-trait = "0.1"
tokio       = { version = "1", features = ["full"] }
tracing     = "0.1"
serde       = { version = "1", features = ["derive"] }
serde_json  = "1"
chrono      = { version = "0.4", features = ["serde"] }
futures     = "0.3"
regex       = "1"

# CDP implementation — feature-gated, NOT in Phase 1
chromiumoxide = { version = "0.7", features = ["tokio-runtime"], default-features = false, optional = true }

[features]
default = []
cdp = ["dep:chromiumoxide"]

[dev-dependencies]
tokio      = { version = "1", features = ["full", "test-util"] }
insta      = { version = "1", features = ["yaml"] }
serde_json = "1"
```

---

## Test Strategy (Phase 1)

### MockSession
A `MockSession` struct implementing all four protocol traits with pre-configured responses:

```rust
pub struct MockSession {
    tree: AxTree,
    dom_responses: HashMap<String, Vec<NodeId>>,
    // etc.
}
```

Exposed publicly behind `#[cfg(any(test, feature = "testing"))]` so downstream consumers can also write tests.

### Test Layers
1. **Unit tests** — `AxTree::query()`, `AxSelector` matching, `AriaRole` serde, `AxState` defaults
2. **Strategy tests** — Each strategy in isolation with MockSession
3. **Chain tests** — Full StrategyChain fallback behavior (AX tree misses -> semantic HTML catches it)
4. **Page API tests** — `Page::find`, `Page::click`, `Page::wait_for` with MockSession
5. **Snapshot tests** — `insta::assert_yaml_snapshot!` on AxTree and ResolveResult serializations

### Test Fixtures
JSON files in `tests/fixtures/` containing serialized AxTree structures representing common page patterns:
- `login_form.json` — form with labeled inputs, submit button
- `nav_landmarks.json` — page with banner, nav, main, contentinfo
- `dynamic_content.json` — aria-live regions, busy states
- `poor_accessibility.json` — div-soup with no ARIA (tests fallback strategies)

---

## Devcontainer

New `.devcontainer/` for the standalone repo. Needs:
- Rust toolchain (1.80+)
- `cargo-nextest`
- Chrome/Chromium headless (for future Phase 2 integration tests)
- Standard Debian bookworm base

---

## Implementation Order (Phase 1)

### Step 1: Scaffold
- [x] Init repo, `Cargo.toml`, `.devcontainer/`, `.gitignore`
- [x] Create `src/lib.rs` with module declarations

### Step 2: Core model types
- [x] `model/value.rs` — `NodeId`, `AxValue`, `Rect`
- [x] `model/role.rs` — `AriaRole` enum with serde
- [x] `model/state.rs` — `AxState`, `Tristate`, `LiveRegion`, `LivePoliteness`
- [x] `model/node.rs` — `AxNode`, `NodeSource`
- [x] `model/selector.rs` — `AxSelector`, `TextMatch`, `StateFilter`, builder methods
- [x] `model/tree.rs` — `AxTree` with `iter()`, `query()`, `landmarks()`, `headings()`
- [x] Unit tests for all model types

### Step 3: Error and protocol traits
- [x] `error.rs` — `WebAxError`
- [x] `protocol/traits.rs` — `BrowserSession`, `AccessibilityProvider`, `DomProvider`, `InputProvider`
- [x] `protocol/mock.rs` — `MockSession` implementing all traits

### Step 4: Strategy chain
- [x] `strategy/resolve.rs` — `ResolveResult`, `Confidence`, `ResolveMethod`, `ResolveStrategy` trait
- [x] `strategy/ax_tree.rs` — `AxTreeStrategy`
- [x] `strategy/semantic_html.rs` — `SemanticHtmlStrategy` with role-to-selector mapping table
- [x] `strategy/css_text.rs` — `CssTextStrategy`
- [x] `strategy/coordinate.rs` — `CoordinateStrategy` stub
- [x] `strategy/mod.rs` — `StrategyChain` orchestrator
- [x] Strategy chain tests with MockSession (including fallback scenarios)

### Step 5: Page API
- [x] `page.rs` — `Page` struct with discovery, interaction, state, navigation methods
- [x] `interaction.rs` — action execution helpers
- [x] `wait.rs` — polling wait with timeout
- [x] `snapshot.rs` — full-page snapshot formatting
- [x] Page API tests with MockSession

### Step 6: Test fixtures and snapshots
- [ ] JSON fixture files for common page patterns
- [x] `insta` snapshot tests for serialized trees and resolve results

---

## Verification

After Phase 1 implementation:
1. `cargo build` — compiles with no warnings
2. `cargo clippy` — zero warnings
3. `cargo nextest run` — all unit + strategy + page API tests pass
4. `cargo doc --open` — public API docs render correctly
5. Mock-based test coverage: every strategy exercised, fallback chain verified, Page API methods tested for success and error cases
6. `insta` snapshots reviewed and accepted
