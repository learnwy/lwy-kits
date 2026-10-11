# lwy-web gates. Biome and tsconfig settings come from lwy-standards, and the generated design
# files from lwy-design; both are mounted next to this repository (../standards, ../design).

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

NPM := npm
STANDARDS := $(abspath $(CURDIR)/../standards)
DESIGN := $(abspath $(CURDIR)/../design)

.PHONY: siblings
siblings:
	@test -f "$(STANDARDS)/biome/biome.json" || { \
		echo "lwy-standards not found at $(STANDARDS): check out libs/standards next to libs/web" >&2; \
		exit 1; }
	@test -f "$(DESIGN)/Cargo.toml" || { \
		echo "lwy-design not found at $(DESIGN): check out libs/design next to libs/web" >&2; \
		exit 1; }

node_modules: package.json package-lock.json
	$(NPM) ci --no-audit --no-fund
	@touch node_modules

.PHONY: check
check: siblings lockfile-check node_modules ## Lockfile registry, Biome lint and format check, type-check every package, the tests, docs currency
	$(NPM) run lint
	$(NPM) run format:check
	$(NPM) run build
	$(NPM) test
	$(MAKE) docs-check

.PHONY: lockfile-check
lockfile-check: siblings ## Every resolved URL in the npm lockfile is on registry.npmjs.org (lwy-standards)
	$(STANDARDS)/lockfile/check.sh package-lock.json

.PHONY: docs
docs: siblings node_modules ## Regenerate the API reference in docs/api with TypeDoc
	$(NPM) run docs

.PHONY: docs-check
docs-check: siblings node_modules ## The committed API reference equals a fresh TypeDoc render
	@fresh=$$(mktemp -d); trap 'rm -rf "$$fresh"' EXIT; \
		$(NPM) run docs -- --out "$$fresh" --logLevel Warn >/dev/null; \
		node scripts/docs-check.mjs docs/api "$$fresh"

.PHONY: test
test: siblings node_modules ## Package tests (Node test runner), incl. generated-file freshness
	$(NPM) test

.PHONY: generate
generate: siblings node_modules ## Regenerate tokens.css and the icon tables from lwy-design
	$(NPM) run generate

.PHONY: fmt
fmt: node_modules ## Format the sources with Biome
	$(NPM) run format

.PHONY: help
help: ## List targets
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk -F':.*?## ' '{printf "  \033[36m%-9s\033[0m %s\n", $$1, $$2}'
