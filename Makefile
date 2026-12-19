SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

CARGO := cargo

.PHONY: standards-check design-check rust-check web-check apple-check check test gate gate-affected help

standards-check: ## Check standards fixtures and lwy-source-scan crate
	$(MAKE) -C standards check
	CARGO_BUILD_JOBS=2 $(CARGO) test --manifest-path standards/crates/lwy-source-scan/Cargo.toml -- --test-threads=1

design-check: ## Check design tokens, icons, i18n, wire, and codegen
	$(MAKE) -C design check

rust-check: ## Check product-agnostic Rust primitives
	$(MAKE) -C rust check

web-check: ## Check @learnwy/* TypeScript/React kits
	$(MAKE) -C web check

apple-check: ## Check LwyKit SwiftPM package (macOS only)
	$(MAKE) -C apple check

check: standards-check design-check rust-check web-check ## Run cross-platform foundation checks

test: check ## Run all foundation checks and tests
	$(MAKE) -C design test
	$(MAKE) -C rust test
	$(MAKE) -C web test

gate: test ## Run full foundation verification gate

gate-affected: ## Run only the foundation lanes affected by changed files
	node scripts/affected-gate.mjs

help: ## List targets
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk -F':.*?## ' '{printf "  \033[36m%-18s\033[0m %s\n", $$1, $$2}'
