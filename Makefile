# lwy-standards self-check: every configuration formats and lints its fixtures without changes,
# and rejects the fixtures under fixtures/rejected/. A change to a configuration that alters
# the accepted style fails here first. Each tool's checks live in make/<tool>.mk; this file holds
# the shared definitions and the `check` aggregate.

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

# pnpm at the version `packageManager` pins, through Node's corepack.
PNPM := COREPACK_ENABLE_DOWNLOAD_PROMPT=0 corepack pnpm
BIOME := node_modules/.bin/biome
TSC := node_modules/.bin/tsc
RUSTFMT := rustfmt --edition 2024 --config-path rust/rustfmt.toml
SWIFTFORMAT := swiftformat --cache ignore --config swift/.swiftformat
SWIFTLINT := swiftlint lint --quiet --no-cache --strict --config swift/.swiftlint.yml
SWIFTLINT_I18N := swiftlint lint --quiet --no-cache --strict --config fixtures/swift-i18n-adopter/.swiftlint.yml

# $(call reject,<command>,<what>): the command must fail on a rejected fixture.
# A rejection proves the rule only when the tool ran it: a Grit plugin that fails to compile also
# exits non-zero, so that output fails the gate instead of passing as a rejection. Biome's
# fixtures do not use this: biome/fixtures-test.mjs holds each to the rule its `rejects:` names.
define reject
	@out=$$($(1) 2>&1); status=$$?; \
	if [ $$status -eq 0 ]; then echo "accepted a rejected fixture: $(2)" >&2; exit 1; \
	elif printf '%s' "$$out" | grep -q "Failed to compile"; then \
	echo "a plugin failed to compile, so the fixture proves nothing: $(2)" >&2; exit 1; \
	else echo "rejected as expected: $(2)"; fi
endef

.PHONY: check
check: lockfile-check versions-check file-length-check folder-layout-check portable-paths-check make-loop-check biome-parity-check editorconfig-check rust-check biome-check tsconfig-check swift-check release-check ci-check public-terms-check ## Run every self-check

include make/repo.mk
include make/biome.mk
include make/rust.mk
include make/swift.mk

.PHONY: help
help: ## List targets
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk -F':.*?## ' '{printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'
