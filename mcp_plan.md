# MCP Server for ax-browse

## Context

ax-browse is an accessibility-first browser automation library with a clean `Page` API wrapping a strategy chain over CDP. We expose it as an MCP server so LLM agents can browse and interact with web pages through accessibility-first element discovery.

## Status

Partially implemented:

- [x] `mcp` feature wired in [Cargo.toml](Cargo.toml) (`rmcp = "1"`, `schemars = "1"`, gated on `cdp`).
- [x] `pub mod mcp;` exposed under the feature in [src/lib.rs](src/lib.rs#L11-L12).
- [x] [src/mcp/mod.rs](src/mcp/mod.rs): `AxBrowseMcp` struct, lazy `ensure_page`, error mapping, `build_selector`, `format_node_summary`, `format_resolve_result`, `format_page_overview`.

Remaining:

- [ ] `src/mcp/tools.rs` — `#[tool_router]` impl with the tool methods + parameter structs.
- [ ] `src/bin/ax_mcp.rs` — stdio entry point.
- [ ] Extend `build_selector` to handle the state filter and the richer selector fields used by tools.
- [ ] Decide auto-snapshot policy for action tools (see Design notes).
- [ ] Shutdown story for the launched Browser + handler `JoinHandle`.

## Architecture

**Crate**: `rmcp = "1"` with the `server` and `transport-io` features (already in Cargo.toml). Use `#[tool_router]` / `#[tool_handler]` macros — the router is generated as a method, **not** stored as a struct field.

**Schemas**: `schemars = "1"` (note: v1 API; field descriptions via `#[schemars(description = "...")]` on each field of the parameter structs).

**Transport**: stdio only for the first cut (logs go to stderr — stdout is the JSON-RPC channel). SSE is out of scope.

**Concurrency**: `Arc<Mutex<Option<Page>>>`. Stdio MCP is a single sequential client, so per-tool serialization is acceptable and intentional.

**Error type**: `pub type McpError = rmcp::Error;` (alias kept stable so tools can move to `rmcp::ErrorData` if a future rmcp release renames it). Constructed via `rmcp::Error::new(ErrorCode(...), Cow::from(msg), None)` — see existing [`to_mcp_error`](src/mcp/mod.rs#L57-L67).

### State

```text
AxBrowseMcp
├── browser:           Arc<chromiumoxide::Browser>
├── _browser_handle:   JoinHandle<()>      // drives the chromiumoxide event loop
└── page:              Arc<Mutex<Option<Page>>>   // lazily initialized via ensure_page()
```

Every tool that touches the page MUST call `self.ensure_page().await?` first, then take the mutex.

### Shutdown

`AxBrowseMcp` should implement `Drop` (or a `shutdown()` called from the binary on stdio EOF) that:

1. Drops the `Page`/`CdpSession` (closes the tab).
2. Calls `browser.close().await` (best effort).
3. Aborts `_browser_handle`.

## Tools

Selector parameters are repeated across most tools. They are grouped behind a single `SelectorParams` struct (used via `#[serde(flatten)]` on the tool's params) so the schema stays uniform:

```rust
#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum NameMatch { Exact, Contains, Regex }

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct StateParams {
    pub disabled: Option<bool>,
    pub expanded: Option<bool>,
    pub focusable: Option<bool>,
    pub hidden: Option<bool>,
    pub selected: Option<bool>,
    pub busy: Option<bool>,
    pub required: Option<bool>,
    /// Tristate: "true" | "false" | "mixed"
    pub checked: Option<String>,
}

#[derive(Debug, Default, Deserialize, schemars::JsonSchema)]
pub struct SelectorParams {
    pub role: Option<String>,
    pub name: Option<String>,
    pub name_match: Option<NameMatch>,    // default: Contains
    pub description: Option<String>,
    pub text: Option<String>,
    pub css: Option<String>,
    pub xpath: Option<String>,
    pub tag: Option<String>,
    pub state: Option<StateParams>,
    pub limit: Option<usize>,
}
```

A closed `NameMatch` enum gives the LLM a deterministic schema and removes the runtime `-32602` branch currently in [`build_selector`](src/mcp/mod.rs#L80-L92). `build_selector` will be extended to consume `SelectorParams` and translate `StateParams` into `StateFilter` (the tristate string is parsed into `Tristate`).

### Tool list (10 tools)

| # | Tool                  | Params                                       | Maps to                                  |
|---|-----------------------|----------------------------------------------|------------------------------------------|
| 1 | `browse_navigate`     | `{ url }`                                    | `page.navigate` → page overview          |
| 2 | `browse_page_info`    | `{}`                                         | `page.url`/`title`/`landmarks`/`headings`|
| 3 | `browse_snapshot`     | `{ formatted: bool = true }`                 | `page.snapshot_formatted` or `snapshot` (JSON via `serde_json` — `AxTree: Serialize`) |
| 4 | `browse_find`         | `SelectorParams`                             | `page.find` → `ResolveResult`            |
| 5 | `browse_click`        | `SelectorParams + { return_snapshot: bool = false }` | `page.click`                       |
| 6 | `browse_type`         | `SelectorParams + { text, clear_first: bool = false, return_snapshot: bool = false }` | `page.type_into` |
| 7 | `browse_select_option`| `SelectorParams + { value }`                 | `page.select`                            |
| 8 | `browse_set_checked`  | `SelectorParams + { checked: bool }`         | `page.check`                             |
| 9 | `browse_wait`         | `SelectorParams + { timeout_ms: u64 = 5000 }`| `page.wait_for`                          |
|10 | `browse_wait_idle`    | `{ timeout_ms: u64 = 5000 }`                 | `page.wait_for_idle`                     |

**Splitting `select` from `check`** matches the underlying [`Page::select`](src/page.rs#L83) and [`Page::check`](src/page.rs#L89) and avoids an ambiguous "either-or" tool schema.

**Auto-snapshot is opt-in** (`return_snapshot: bool`, default false) on `browse_click` and `browse_type`. Snapshots can be large; the LLM can request one explicitly when needed. The default action response is just `format_node_summary(&node)` plus a one-line confirmation.

**Out of scope for v1** (note for follow-up): `browse_evaluate` (raw JS escape hatch), `browse_back`/`browse_forward`/`browse_reload`, `browse_screenshot`.

## Files

### To create

**`src/mcp/tools.rs`**

- One `#[tool_router]` `impl AxBrowseMcp` block containing all `#[tool]` methods.
- One parameter struct per tool (or per-tool wrapper that flattens `SelectorParams`).
- Each method: `ensure_page` → lock page → call `Page` API → map error via [`to_mcp_error`](src/mcp/mod.rs#L57) → return `Ok(CallToolResult::success(vec![Content::text(...)]))`.
- `#[tool_handler] impl ServerHandler for AxBrowseMcp` with `get_info()` returning server name/version/instructions and tool capability.

**`src/bin/ax_mcp.rs`**

- CLI: optional `--chromium <path>` (also honored via `CHROMIUM_PATH` env, already supported by [`CdpLauncher`](src/protocol/cdp/mod.rs#L121-L125)).
- Initialize `tracing_subscriber` writing to **stderr** (`.with_writer(std::io::stderr)`).
- `let server = AxBrowseMcp::new(args.chromium).await?;`
- Serve over stdio: `server.serve(stdio()).await?.waiting().await?;` (rmcp 1.x pattern — confirm against the version in lockfile).
- On exit, run shutdown sequence.

### To modify

- [src/mcp/mod.rs](src/mcp/mod.rs): extend `build_selector` to accept the full `SelectorParams` (description, text, css, xpath, tag, state, limit). Add `tristate_from_str`. Drop the `name_match` string match arm in favor of the enum.

No changes needed to `Cargo.toml` or `src/lib.rs`.

## Error mapping

Already implemented in [`to_mcp_error`](src/mcp/mod.rs#L57-L67). Codes are inside the JSON-RPC server-error range (`-32000..=-32099`):

| WebAxError variant   | code     |
|----------------------|----------|
| `NoMatch`            | `-32001` |
| `AmbiguousMatch`     | `-32002` |
| `NotInteractable`    | `-32003` |
| `Timeout`            | `-32004` |
| _other_              | `-32603` |

## Verification plan

1. **Build**: `cargo build --features mcp`.
2. **Unit tests** (in `src/mcp/mod.rs` under `#[cfg(test)]`): `build_selector` for each combination, `tristate_from_str`, `format_node_summary`, `format_resolve_result`. These do not need a browser.
3. **Manual test** with Claude Desktop (`claude_desktop_config.json`) **or** Claude Code (`.mcp.json`):
   ```json
   {
     "mcpServers": {
       "ax-browse": {
         "command": "cargo",
         "args": ["run", "--features", "mcp", "--bin", "ax-mcp"]
       }
     }
   }
   ```
4. **Smoke test**: `browse_navigate` to a known site, then `browse_page_info`, then `browse_find` for a button by role+name.
5. **Regression**: navigate to the W3C BAD before/after pages and compare landmark counts via `browse_page_info`.
