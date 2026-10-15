# lwy-design gates. Formatting and lint settings come from lwy-standards, mounted next to this
# repository at ../standards.

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

CARGO := cargo
STANDARDS := $(abspath $(CURDIR)/../standards)

.PHONY: standards
standards:
	@test -f "$(STANDARDS)/rust/rustfmt.toml" || { \
		echo "lwy-standards not found at $(STANDARDS): check out libs/standards next to libs/design" >&2; \
		exit 1; }

.PHONY: check
check: standards file-length ## rustfmt check, Clippy with warnings denied, then the crate tests
	$(CARGO) fmt --all -- --check
	$(CARGO) clippy --workspace --all-targets -- -D warnings
	$(CARGO) test --workspace

.PHONY: file-length
file-length: standards ## Every maintained source file has at most 400 lines (lwy-standards)
	"$(STANDARDS)/file-length/check.sh"

.PHONY: test
test: standards ## Crate tests (resources, renderers, standards parity)
	$(CARGO) test --workspace

.PHONY: fmt
fmt: ## Format the Rust sources
	$(CARGO) fmt --all

.PHONY: help
help: ## List targets
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk -F':.*?## ' '{printf "  \033[36m%-8s\033[0m %s\n", $$1, $$2}'
