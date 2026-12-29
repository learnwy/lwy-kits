# lwy-web gates. Biome and tsconfig settings come from lwy-standards, and the generated design
# files from lwy-design; both are mounted next to this repository (../standards, ../design).

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

# pnpm at the version `packageManager` pins, through Node's corepack.
PNPM := COREPACK_ENABLE_DOWNLOAD_PROMPT=0 corepack pnpm
STANDARDS := $(abspath $(CURDIR)/../standards)
DESIGN := $(abspath $(CURDIR)/../design)
# The i18n generator, built from lwy-design's workspace (the same pattern in every repository).
I18N := cargo run --quiet --manifest-path $(DESIGN)/Cargo.toml --bin lwy-i18n --

.PHONY: siblings
siblings:
	@test -f "$(STANDARDS)/biome/biome.json" || { \
		echo "lwy-standards not found at $(STANDARDS): check out libs/standards next to libs/web" >&2; \
		exit 1; }
	@test -f "$(DESIGN)/Cargo.toml" || { \
		echo "lwy-design not found at $(DESIGN): check out libs/design next to libs/web" >&2; \
		exit 1; }

node_modules: package.json pnpm-workspace.yaml pnpm-lock.yaml $(wildcard packages/*/package.json)
	$(PNPM) install --frozen-lockfile
	@touch node_modules

.PHONY: check
check: siblings lockfile-check file-length folder-layout make-loops public-terms-check biome-plugins i18n-check node_modules ## Lockfile registry, file length, folder cap, public terms, Biome plugin parity, i18n, Biome lint and format check, type-check every package, the tests, docs currency
	$(PNPM) run lint
	$(PNPM) run format:check
	$(PNPM) -r run build
	$(PNPM) run dist
	$(PNPM) test
	$(MAKE) docs-check

# The packages npm receives, built from the same sources (scripts/build-dist.mjs). Only each
# package's dist/ is packed or published; the sources and the repository stay private.
PUBLISHED := presentation host ui plugin-sdk topology
NPM_REGISTRY := https://registry.npmjs.org/

.PHONY: dist
dist: siblings node_modules ## Build each published package (presentation, host, ui) into its dist/ and check it
	$(PNPM) run dist

.PHONY: pack
pack: dist ## Pack each published dist/ into pack/ for review (npm pack); nothing is published
	@rm -rf pack && mkdir -p pack
	@for p in $(PUBLISHED); do \
		npm pack "packages/$$p/dist" --pack-destination pack --registry $(NPM_REGISTRY) || exit 1; \
	done

# A version npm already has is skipped (npm never takes a version twice), so a run that stopped
# part-way, for example on an expired one-time password, is finished by running it again. Only
# once every package is on npm does it push the release commit and its tag (exact refs, after a
# fast-forward check): a pushed release tag always names a published version.
.PHONY: publish
publish: dist ## Publish each dist/ to public npm (needs your npm login), then push the release commit and tag; only from the clean, tagged v<version> release
	@test -z "$$(git status --porcelain)" || { echo "publish: the working tree is not clean" >&2; exit 1; }
	@version=$$(jq -r .version package.json); \
		git describe --exact-match --tags HEAD 2>/dev/null | grep -qx "v$$version" || { \
		echo "publish: HEAD is not the v$$version release tag; run the release script first" >&2; exit 1; }
	@for p in $(PUBLISHED); do \
		spec=$$(jq -r '.name + "@" + .version' "packages/$$p/dist/package.json") || exit 1; \
		if npm view "$$spec" version --registry $(NPM_REGISTRY) >/dev/null 2>&1; then \
			echo "publish: $$spec is already on npm; skipped"; continue; \
		fi; \
		npm publish "packages/$$p/dist" --access public --registry $(NPM_REGISTRY) || exit 1; \
	done
	@oid=$$(git rev-parse HEAD); tag="v$$(jq -r .version package.json)"; \
		git fetch -q origin main && git merge-base --is-ancestor origin/main "$$oid" || { \
		echo "publish: published, but origin/main is not an ancestor of $$oid; push the commit and $$tag yourself" >&2; exit 1; }; \
		git push origin "$$oid:refs/heads/main" && git push origin "refs/tags/$$tag" && \
		echo "publish: pushed $$oid and $$tag"

.PHONY: lockfile-check
lockfile-check: siblings ## Every lockfile package comes from registry.npmjs.org; the catalog equals the shared version catalog (lwy-standards)
	$(STANDARDS)/lockfile/check.sh pnpm-lock.yaml
	$(STANDARDS)/versions/check.sh pnpm-workspace.yaml

.PHONY: file-length
file-length: siblings ## Every maintained source file has at most 400 lines (lwy-standards)
	"$(STANDARDS)/file-length/check.sh"

.PHONY: folder-layout
folder-layout: siblings ## A folder holds at most 8 maintained source files directly (lwy-standards)
	"$(STANDARDS)/folder-layout/check.sh"

.PHONY: biome-plugins
biome-plugins: siblings ## The root biome.jsonc enables every required shared plugin (lwy-standards; this kit is the exempted owner of no-raw-controls)
	node "$(STANDARDS)/biome/plugins-check.mjs" biome.jsonc

.PHONY: make-loops
make-loops: siblings ## Every recipe for loop stops on failure (lwy-standards; Make 3.81 ignores .SHELLFLAGS)
	"$(STANDARDS)/make/loop-check.sh" $(MAKEFILE_LIST)

.PHONY: public-terms-check
public-terms-check: siblings ## Tracked text files contain no disallowed private terms (lwy-standards)
	"$(STANDARDS)/public-terms/check.sh"

.PHONY: docs
docs: siblings node_modules ## Regenerate the API reference in docs/api with TypeDoc
	$(PNPM) run docs

.PHONY: docs-check
docs-check: siblings node_modules ## The committed API reference equals a fresh TypeDoc render
	@fresh=$$(mktemp -d); trap 'rm -rf "$$fresh"' EXIT; \
		$(PNPM) run docs --out "$$fresh" --logLevel Warn >/dev/null; \
		node scripts/docs-check.mjs docs/api "$$fresh"

.PHONY: test
test: siblings node_modules ## Package tests (Node test runner), incl. generated-file freshness
	$(PNPM) test

.PHONY: i18n
i18n: siblings ## Regenerate every <name>.strings.ts from its catalog (lwy-i18n, i18n.toml)
	$(I18N) generate

.PHONY: i18n-check
i18n-check: siblings ## Generated i18n modules equal a fresh render; the i18n audit and unused-key check pass
	$(I18N) check

.PHONY: generate
generate: siblings node_modules ## Regenerate tokens.css, the icon tables, and the @learnwy/host wire contracts and fixtures from lwy-design
	$(PNPM) run generate

.PHONY: fmt
fmt: node_modules ## Format the sources with Biome
	$(PNPM) run format

.PHONY: help
help: ## List targets
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk -F':.*?## ' '{printf "  \033[36m%-9s\033[0m %s\n", $$1, $$2}'
