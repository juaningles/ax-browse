# ax-browse — Remaining Tasks

## Status
Phase 1 complete. 60 tests passing (56 unit + 4 snapshot). Zero warnings. Ready for Phase 2.

## Must Do: Build & Fix — DONE

- [x] Open devcontainer and run `cargo build` in `ax-browse/`
- [x] Fix any compilation errors
- [x] Run `cargo clippy` and fix all warnings
- [x] Run `cargo test` and verify all tests pass

### Fixes Applied

- `NodeId`: added `PartialOrd, Ord` derives (needed as `BTreeMap` key)
- `SharedState`: added `#[derive(Debug)]` (needed for `.expect()`)
- `MockSession::with_state_mut`: use explicit `drop()` calls instead of `ax: _` destructuring — `_` in struct patterns doesn't guarantee Arc clone drops before the next statement
- `query_name_contains` test: "ail" matched both "Email" and "det**ail**s"; changed to "mail"
- Removed 4 unused imports across `css_text.rs`, `semantic_html.rs`, `page.rs`

## Must Do: Static Verification — DONE

- [x] All `mod` declarations verified (clean build proves this)
- [x] All `use crate::` imports resolve (clean build proves this)
- [x] All `pub use` re-exports valid (clean build proves this)
- [x] Trait impl signatures match (clean build proves this)
- [x] `futures` was already removed from `Cargo.toml` before this session

## Should Do: Test Fixtures & Snapshots — DONE

- [x] Add `insta` snapshot tests for `AxTree` serialization (YAML snapshots)
- [x] Add `insta` snapshot tests for `ResolveResult` serialization (ax-tree + css fallback)
- [x] Review and accept `insta` snapshots (`cargo insta accept`)

## Should Do: Devcontainer

- [x] Create `.devcontainer/Dockerfile` for standalone ax-browse repo (Rust 1.80+, cargo-nextest, Chromium headless for Phase 2)
- [x] Create `.devcontainer/devcontainer.json`
- [ ] Test devcontainer build and `cargo build` inside it

## Phase 2 (Future)

- [x] Implement CDP backend (`protocol/cdp/` module) using `chromiumoxide`
- [ ] Add integration tests with real Chrome headless
- [ ] Implement `CoordinateStrategy` (vision-model-based element detection)
- [ ] Add `aria-live` region event subscription for dynamic content observation
- [ ] Extract to standalone git repository outside catmyfiles
- [ ] Publish to crates.io (if desired)

## File Inventory

```
ax-browse/
├── Cargo.toml
├── .gitignore
├── TO_DO.md              ← you are here
└── src/
    ├── lib.rs              — public API re-exports
    ├── error.rs            — WebAxError enum
    ├── page.rs             — Page (main entry point)
    ├── interaction.rs      — click, type, select, check helpers
    ├── wait.rs             — polling wait for elements / idle
    ├── snapshot.rs         — AX tree snapshot + text formatter
    ├── model/
    │   ├── mod.rs
    │   ├── value.rs        — NodeId, AxValue, Rect
    │   ├── role.rs         — AriaRole enum (WAI-ARIA 1.2)
    │   ├── state.rs        — AxState, Tristate, LiveRegion
    │   ├── node.rs         — AxNode, NodeSource, iterator
    │   ├── selector.rs     — AxSelector, TextMatch, StateFilter
    │   └── tree.rs         — AxTree with query/traversal
    ├── protocol/
    │   ├── mod.rs
    │   ├── traits.rs       — BrowserSession, AccessibilityProvider, DomProvider, InputProvider
    │   └── mock.rs         — MockSession + sample trees for testing
    └── strategy/
        ├── mod.rs          — StrategyChain orchestrator + integration tests
        ├── resolve.rs      — ResolveResult, Confidence, ResolveStrategy trait
        ├── ax_tree.rs      — Strategy 1: accessibility tree (High confidence)
        ├── semantic_html.rs— Strategy 2: role→CSS mapping (Medium confidence)
        ├── css_text.rs     — Strategy 3: CSS/XPath/text fallback (Low confidence)
        └── coordinate.rs   — Strategy 4: stub for future vision methods
```
