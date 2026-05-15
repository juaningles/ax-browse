# ax-browse — test runner frontend
#
# Requires: cargo, a Chromium binary (set CHROMIUM_PATH or have chromium on PATH)
#
# Usage:
#   make test             — run all tests (unit + integration + site suites)
#   make unit             — unit tests only (no browser needed)
#   make sites            — all live site suites
#   make site-deque-mars  — single site suite
#   make check            — clippy + format check
#   make quick            — unit + clippy (no network)

.PHONY: all test unit sites check quick clean
.PHONY: site-deque-mars site-deque-hub site-w3c-bad
.PHONY: site-html5 site-inclusive site-wave
.PHONY: mcp mcp-build mcp-run

CARGO       ?= cargo
CARGO_FLAGS ?=
TEST_FLAGS  ?= -- --nocapture

# ---------------------------------------------------------------------------
# Aggregate targets
# ---------------------------------------------------------------------------

all: check test

test: unit sites

quick: unit check

# ---------------------------------------------------------------------------
# Unit & snapshot tests (no browser required)
# ---------------------------------------------------------------------------

unit:
	$(CARGO) test $(CARGO_FLAGS) $(TEST_FLAGS)

# ---------------------------------------------------------------------------
# All live site integration suites (requires cdp feature + Chromium)
# ---------------------------------------------------------------------------

sites: site-deque-mars site-deque-hub site-w3c-bad site-html5 site-inclusive site-wave

# ---------------------------------------------------------------------------
# Individual site suites
# ---------------------------------------------------------------------------

site-deque-mars:
	$(CARGO) test --features cdp --test site_deque_mars $(CARGO_FLAGS) $(TEST_FLAGS)

site-deque-hub:
	$(CARGO) test --features cdp --test site_deque_demo_hub $(CARGO_FLAGS) $(TEST_FLAGS)

site-w3c-bad:
	$(CARGO) test --features cdp --test site_w3c_bad $(CARGO_FLAGS) $(TEST_FLAGS)

site-html5:
	$(CARGO) test --features cdp --test site_html5_accessibility $(CARGO_FLAGS) $(TEST_FLAGS)

site-inclusive:
	$(CARGO) test --features cdp --test site_inclusive_components $(CARGO_FLAGS) $(TEST_FLAGS)

site-wave:
	$(CARGO) test --features cdp --test site_wave_webaim $(CARGO_FLAGS) $(TEST_FLAGS)

# ---------------------------------------------------------------------------
# Code quality
# ---------------------------------------------------------------------------

check:
	$(CARGO) clippy --all-targets --features cdp $(CARGO_FLAGS) -- -D warnings
	$(CARGO) fmt -- --check

fmt:
	$(CARGO) fmt

# ---------------------------------------------------------------------------
# Integration tests (existing cdp_integration + snapshots)
# ---------------------------------------------------------------------------

integration:
	$(CARGO) test --features cdp --test cdp_integration $(CARGO_FLAGS) $(TEST_FLAGS)

snapshots:
	$(CARGO) test --test snapshots $(CARGO_FLAGS) $(TEST_FLAGS)

# ---------------------------------------------------------------------------
# MCP server
# ---------------------------------------------------------------------------

mcp-build:
	$(CARGO) build --features mcp --bin ax-mcp $(CARGO_FLAGS)

mcp-run:
	$(CARGO) run --features mcp --bin ax-mcp $(CARGO_FLAGS)

mcp-test:
	$(CARGO) test --features mcp $(CARGO_FLAGS) $(TEST_FLAGS)

# ---------------------------------------------------------------------------
# Build
# ---------------------------------------------------------------------------

build:
	$(CARGO) build --features cdp $(CARGO_FLAGS)

build-mcp:
	$(CARGO) build --features mcp --bin ax-mcp $(CARGO_FLAGS)

build-release:
	$(CARGO) build --features cdp --release $(CARGO_FLAGS)

build-mcp-release:
	$(CARGO) build --features mcp --bin ax-mcp --release $(CARGO_FLAGS)

# ---------------------------------------------------------------------------
# Cleanup
# ---------------------------------------------------------------------------

clean:
	$(CARGO) clean

# ---------------------------------------------------------------------------
# Help
# ---------------------------------------------------------------------------

help:
	@echo ""
	@echo "  ax-browse test targets"
	@echo "  ====================="
	@echo ""
	@echo "  make test              all tests (unit + site suites)"
	@echo "  make unit              unit & snapshot tests (no browser)"
	@echo "  make sites             all live site suites (needs Chromium)"
	@echo "  make quick             unit + clippy (no network)"
	@echo ""
	@echo "  make site-deque-mars   Deque MarsCommuter demo"
	@echo "  make site-deque-hub    Deque Demo Hub + Dream Destination"
	@echo "  make site-w3c-bad      W3C Before/After Demonstration"
	@echo "  make site-html5        HTML5 Accessibility"
	@echo "  make site-inclusive    Inclusive Components"
	@echo "  make site-wave         WAVE WebAIM tool page"
	@echo ""
	@echo "  make integration       existing CDP integration tests"
	@echo "  make snapshots         Insta snapshot tests"
	@echo "  make check             clippy + fmt check"
	@echo "  make fmt               auto-format code"
	@echo "  make build             debug build with cdp"
	@echo "  make build-release     release build with cdp"
	@echo ""
	@echo "  make mcp-build         build MCP server binary"
	@echo "  make mcp-run           run MCP server (stdio)"
	@echo "  make mcp-test          run tests with mcp feature"
	@echo "  make build-mcp-release release build of MCP server"
	@echo ""
	@echo "  make clean             cargo clean"
	@echo ""
	@echo "  Variables:"
	@echo "    CARGO=cargo          cargo binary"
	@echo "    CARGO_FLAGS=         extra flags for cargo"
	@echo "    TEST_FLAGS=-- --nocapture   extra flags after --"
	@echo ""
