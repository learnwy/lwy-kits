# lwy-standards self-check: every configuration formats and lints its fixtures without changes,
# and rejects the fixtures under fixtures/rejected/. A change to a configuration that alters
# the accepted style fails here first.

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
define reject
	@if $(1) >/dev/null 2>&1; then echo "accepted a rejected fixture: $(2)" >&2; exit 1; \
	else echo "rejected as expected: $(2)"; fi
endef

.PHONY: check
check: lockfile-check versions-check file-length-check make-loop-check biome-parity-check editorconfig-check rust-check biome-check tsconfig-check swift-check release-check ci-check ## Run every self-check

.PHONY: file-length-check
file-length-check: ## The 400-line checker against fixture repositories, then on this repository
	file-length/test.sh
	file-length/check.sh

.PHONY: make-loop-check
make-loop-check: ## The recipe-loop lint against its fixtures, then on this Makefile
	make/test.sh
	make/loop-check.sh $(MAKEFILE_LIST)

.PHONY: biome-parity-check
biome-parity-check: ## The Biome plugin parity check (biome/required-plugins.txt) against its fixtures
	biome/plugins-test.sh

.PHONY: lockfile-check
lockfile-check: ## Every package in this repository's pnpm lockfile comes from registry.npmjs.org
	lockfile/test.sh
	lockfile/check.sh pnpm-lock.yaml

.PHONY: versions-check
versions-check: ## The version-catalog checker against fixtures, then this repository's own tool pins
	versions/test.sh
	versions/check.sh package.json

.PHONY: ci-check
ci-check: ## This repository's own workflow equals the gate template it ships
	diff ci/gate.yml .github/workflows/gate.yml

.PHONY: release-check
release-check: ## The release script against throwaway fixture repositories
	release/test.sh

.PHONY: editorconfig-check
editorconfig-check: ## This repository's own .editorconfig equals the one it ships
	diff .editorconfig editorconfig/.editorconfig

.PHONY: rust-check
rust-check: ## rustfmt and the Clippy preset on fixtures/rust
	$(RUSTFMT) --check fixtures/rust/src/lib.rs
	$(call reject,$(RUSTFMT) --check fixtures/rejected/rust/unformatted.rs,rustfmt)
	diff <(sed -n '/^\[workspace\.lints/,$$p' rust/workspace-lints.toml) \
		<(sed -n '/^\[workspace\.lints/,$$p' fixtures/rust/Cargo.toml)
	cd fixtures/rust && cargo clippy --quiet --all-targets -- -D warnings
	cd fixtures/rust && cargo test --quiet
	diff <(sed -n '/^\[workspace\.lints/,$$p' rust/workspace-lints.toml) \
		<(sed -n '/^\[workspace\.lints/,$$p' fixtures/rejected/rust-print/Cargo.toml)
	$(call reject,cd fixtures/rejected/rust-print && cargo clippy --quiet -- -D warnings,clippy print_stdout)
	cd fixtures/rust && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet --all-targets -- -D warnings
	$(call reject,cd fixtures/rejected/rust-ambient && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet -- -D warnings,clippy disallowed_methods)
	$(call reject,cd fixtures/rejected/rust-spawn && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet -- -D warnings,clippy disallowed_methods (raw subprocess))
	$(call reject,cd fixtures/rejected/rust-exit && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet -- -D warnings,clippy disallowed_methods (process exit))
	$(call reject,cd fixtures/rejected/rust-lock && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet -- -D warnings,clippy disallowed_methods (hand-rolled file lock))
	@# Every `allow-invalid = true` path resolves and fires (a typo there is otherwise inert).
	rust/allow-invalid-test.sh

node_modules: package.json pnpm-lock.yaml
	$(PNPM) install --frozen-lockfile
	@touch node_modules

.PHONY: biome-check
biome-check: node_modules ## Biome format and lint on fixtures/biome
	$(BIOME) format --config-path biome fixtures/biome
	$(BIOME) lint --error-on-warnings --config-path biome fixtures/biome
	$(call reject,$(BIOME) format --config-path biome fixtures/rejected/biome/format.ts,biome format)
	$(call reject,$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome/lint.ts,biome lint)
	$(call reject,$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome/console.ts,biome noConsole)
	$(call reject,$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome/index-import.ts,biome noRestrictedImports index)
	$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/biome
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome/ts-extension.ts,biome no-ts-import-extension plugin)
	@# The i18n fixtures are clean without the plugins, so each rejection below is the plugin's.
	$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome-i18n
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-i18n/cjk-literal.ts,biome no-cjk-literal plugin (string))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-i18n/cjk-jsx.tsx,biome no-cjk-literal plugin (JSX))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-i18n/inline-dictionary.ts,biome no-handwritten-i18n plugin (dictionary))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-i18n/literal-locale.ts,biome no-handwritten-i18n plugin (literal locale))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-i18n/locale-branch.ts,biome no-handwritten-i18n plugin (locale branch))
	@# The raw-control fixtures are clean without the plugin, so each rejection below is the plugin's.
	$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome-controls
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-controls/raw-button.tsx,biome no-raw-controls plugin (button))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-controls/raw-input.tsx,biome no-raw-controls plugin (input))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-controls/raw-textarea.tsx,biome no-raw-controls plugin (textarea))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-controls/raw-select.tsx,biome no-raw-controls plugin (select))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-controls/raw-table.tsx,biome no-raw-controls plugin (table))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-controls/window-confirm.ts,biome no-raw-controls plugin (window.confirm))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-controls/window-prompt.ts,biome no-raw-controls plugin (window.prompt))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-controls/global-alert.ts,biome no-raw-controls plugin (globalThis.alert))
	@# The host fixtures are clean without the plugins, so each rejection below is the plugin's.
	$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome-host
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-host/date-now.ts,biome no-ambient-clock plugin (Date.now))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-host/new-date.ts,biome no-ambient-clock plugin (new Date))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-host/local-storage.ts,biome no-raw-local-storage plugin (bare))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-host/window-local-storage.ts,biome no-raw-local-storage plugin (window))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-host/session-storage.ts,biome no-raw-local-storage plugin (sessionStorage))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-host/raw-browser-launch.mjs,biome no-raw-browser-launch plugin)
	@# The pinned-size fixtures are clean without the plugin, so each rejection below is the plugin's.
	@# fixtures/biome-tests holds the allowed forms, linted through the adopter only: without the
	@# plugin its `biome-ignore` is an unused suppression, which is a warning.
	$(BIOME) format --config-path biome fixtures/biome-tests fixtures/rejected/biome-tests
	$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/biome-tests
	$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome-tests
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-tests/pinned-length.test.mjs,biome no-pinned-collection-size plugin (.length))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-tests/pinned-size-reversed.test.mjs,biome no-pinned-collection-size plugin (reversed .size))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-tests/pinned-count.browser.mjs,biome no-pinned-collection-size plugin (Playwright count))
	@# The theme fixtures (colour, font size, relative time) are clean without the plugins, so each
	@# rejection below is the plugin's; fixtures/biome/theme-tokens.* above are their controls.
	$(BIOME) format --config-path biome fixtures/rejected/biome-theme
	$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome-theme
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/palette-class.tsx,biome no-raw-colour plugin (palette class))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/arbitrary-colour.tsx,biome no-raw-colour plugin (arbitrary colour class))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/dark-variant.tsx,biome no-raw-colour plugin (dark: variant))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/hex-colour.ts,biome no-raw-colour plugin (hex string))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/rgb-colour.ts,biome no-raw-colour plugin (rgba string))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/hex-colour.css,biome no-raw-colour-css plugin (hex))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/rgb-colour.css,biome no-raw-colour-css plugin (rgb))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/font-size-class.tsx,biome no-raw-font-size plugin (text-[Npx]))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/font-size-style.tsx,biome no-raw-font-size plugin (inline fontSize))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/font-size.css,biome no-raw-font-size-css plugin)
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/rejected/biome-theme/relative-time.ts,biome no-raw-relative-time plugin)
	@# The bundle-import fixtures are clean without the plugin, so each rejection below is the plugin's.
	@# The plugin reads each file's place under `src/`, so the fixtures keep a bundle's layout.
	$(BIOME) format --config-path biome fixtures/biome-bundle fixtures/rejected/biome-bundle
	$(BIOME) lint --error-on-warnings --config-path fixtures/biome-bundle-adopter fixtures/biome-bundle
	$(BIOME) lint --error-on-warnings --config-path biome fixtures/rejected/biome-bundle
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-bundle-adopter fixtures/rejected/biome-bundle/src/node-import.ts,biome no-foreign-bundle-import plugin (node:))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-bundle-adopter fixtures/rejected/biome-bundle/src/foreign-package.ts,biome no-foreign-bundle-import plugin (package))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-bundle-adopter fixtures/rejected/biome-bundle/src/escape-from-src.ts,biome no-foreign-bundle-import plugin (climb from src))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-bundle-adopter fixtures/rejected/biome-bundle/src/entity/escape-from-entity.ts,biome no-foreign-bundle-import plugin (climb from an entity))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-bundle-adopter fixtures/rejected/biome-bundle/src/entity/climb-after-name.ts,biome no-foreign-bundle-import plugin (.. after a name))
	$(call reject,$(BIOME) lint --error-on-warnings --config-path fixtures/biome-bundle-adopter fixtures/rejected/biome-bundle/src/dynamic-escape.ts,biome no-foreign-bundle-import plugin (dynamic import))

.PHONY: tsconfig-check
tsconfig-check: node_modules ## Type-check the TypeScript fixtures with the base tsconfig
	$(TSC) -p fixtures/tsconfig
	$(call reject,$(TSC) -p fixtures/rejected/tsconfig,tsc TS5097 .ts import extension)

.PHONY: swift-check
swift-check: ## SwiftFormat and SwiftLint on fixtures/swift
	$(SWIFTFORMAT) --lint fixtures/swift
	$(SWIFTLINT) fixtures/swift
	$(call reject,$(SWIFTFORMAT) --lint fixtures/rejected/swift,swiftformat)
	$(call reject,$(SWIFTLINT) fixtures/rejected/swift-lint,swiftlint)
	$(call reject,$(SWIFTLINT) fixtures/rejected/swift-print,swiftlint no_print_or_nslog)
	$(call reject,$(SWIFTLINT) fixtures/rejected/swift-env,swiftlint no_ambient_environment)
	$(call reject,$(SWIFTLINT) fixtures/rejected/swift-pinned-count,swiftlint no_pinned_collection_size (XCTAssertEqual))
	$(call reject,$(SWIFTLINT) fixtures/rejected/swift-pinned-expect,swiftlint no_pinned_collection_size (#expect))
	@# The i18n rules are opt-in: the base accepts their fixtures, an adopter rejects each one.
	$(SWIFTLINT) fixtures/rejected/swift-cjk-literal fixtures/rejected/swift-cjk-comment fixtures/rejected/swift-l10n-key
	$(SWIFTLINT_I18N) fixtures/swift
	$(call reject,$(SWIFTLINT_I18N) fixtures/rejected/swift-cjk-literal,swiftlint no_cjk_literal)
	$(call reject,$(SWIFTLINT_I18N) fixtures/rejected/swift-cjk-comment,swiftlint no_cjk_comment)
	$(call reject,$(SWIFTLINT_I18N) fixtures/rejected/swift-l10n-key,swiftlint no_raw_l10n_key)

.PHONY: help
help: ## List targets
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk -F':.*?## ' '{printf "  \033[36m%-15s\033[0m %s\n", $$1, $$2}'
