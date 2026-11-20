# lwy-apple gates. SwiftFormat and SwiftLint settings come from lwy-standards, and the generated
# design files from lwy-design; both are mounted next to this repository (../standards, ../design).

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

KIT := LwyKit
STANDARDS := $(abspath $(CURDIR)/../standards)
DESIGN := $(abspath $(CURDIR)/../design)
DESIGN_GEN := cargo run --quiet --manifest-path "$(DESIGN)/Cargo.toml" --bin lwy-design-gen --
WIRE_GEN := cargo run --quiet --manifest-path "$(DESIGN)/Cargo.toml" --bin lwy-wire-gen --
I18N := cargo run --quiet --manifest-path "$(DESIGN)/Cargo.toml" --bin lwy-i18n --

.PHONY: siblings
siblings:
	@test -f "$(STANDARDS)/swift/.swiftformat" || { \
		echo "lwy-standards not found at $(STANDARDS): check out libs/standards next to libs/apple" >&2; \
		exit 1; }
	@test -f "$(DESIGN)/Cargo.toml" || { \
		echo "lwy-design not found at $(DESIGN): check out libs/design next to libs/apple" >&2; \
		exit 1; }

.PHONY: check
check: editorconfig file-length folder-layout make-loops i18n-check lint lint-rules test docs ## .editorconfig parity, file length, folder cap, i18n, SwiftFormat lint, SwiftLint strict and its rule fixtures, the package tests, the DocC build

.PHONY: file-length
file-length: siblings ## Every maintained source file has at most 400 lines (lwy-standards; generated files declare themselves)
	"$(STANDARDS)/file-length/check.sh"

.PHONY: folder-layout
folder-layout: siblings ## A folder holds at most 8 maintained source files directly (lwy-standards)
	"$(STANDARDS)/folder-layout/check.sh"

.PHONY: make-loops
make-loops: siblings ## Every recipe for loop stops on failure (lwy-standards; Make 3.81 ignores .SHELLFLAGS)
	"$(STANDARDS)/make/loop-check.sh" $(MAKEFILE_LIST)

.PHONY: i18n
i18n: siblings ## Regenerate LwyKitStringKey.swift from the kit's key contract (LwyKit/i18n/keys.json)
	$(I18N) generate --manifest i18n.toml

.PHONY: i18n-check
i18n-check: siblings ## The key enum is fresh, every contract key is used, no CJK in the kit's sources
	$(I18N) check --manifest i18n.toml

# DocC archives of every library, built from symbol graphs with the toolchain's docc (no package
# plugin) into a never-indexed directory that git ignores.
DOCS := $(abspath $(CURDIR)/build-docc)
MODULES := LwyCore LwyI18n LwyDesign LwyUI LwyDaemon LwyWorkspace

.PHONY: docs
docs: ## Build the DocC archive of every LwyKit library into build-docc/ (warnings fail)
	mkdir -p $(DOCS)
	touch $(DOCS)/.metadata_never_index
	@# The graphs come from the package's own build (shared with `swift test`); old graph
	@# directories are removed first so only this run's graphs, from one directory, are used.
	@[ ! -d $(KIT)/.build ] || find $(KIT)/.build -type d -name symbolgraph -prune -exec rm -rf {} +
	cd $(KIT) && swift package dump-symbol-graph --minimum-access-level public
	@graphs=$$(find $(KIT)/.build -type d -name symbolgraph); \
	test "$$(printf '%s\n' "$$graphs" | grep -c .)" = 1 || \
		{ echo "expected one symbolgraph directory under $(KIT)/.build, found: $$graphs" >&2; exit 1; }; \
	for module in $(MODULES); do \
		rm -rf "$(DOCS)/graphs/$$module" "$(DOCS)/$$module.doccarchive"; \
		mkdir -p "$(DOCS)/graphs/$$module"; \
		cp "$$graphs/$$module.symbols.json" "$(DOCS)/graphs/$$module/" || exit 1; \
		cp "$$graphs/$$module"@*.symbols.json "$(DOCS)/graphs/$$module/" 2>/dev/null || true; \
		xcrun docc convert "$(KIT)/Sources/$$module/$$module.docc" \
			--additional-symbol-graph-dir "$(DOCS)/graphs/$$module" \
			--output-path "$(DOCS)/$$module.doccarchive" \
			--fallback-display-name "$$module" \
			--fallback-bundle-identifier "learnwy.lwy-apple.$$module" \
			--warnings-as-errors >/dev/null || exit 1; \
		echo "docc: $$module"; \
	done

.PHONY: editorconfig
editorconfig: siblings ## The repository's .editorconfig equals lwy-standards' copy
	diff .editorconfig "$(STANDARDS)/editorconfig/.editorconfig"

.PHONY: lint
lint: siblings ## SwiftFormat (--lint) and SwiftLint (--strict) with the lwy-standards configurations
	swiftformat --lint --cache ignore --base-config "$(STANDARDS)/swift/.swiftformat" .
	swiftlint lint --quiet --no-cache --strict --baseline .swiftlint-baseline.json

# The kit's custom rules against lint-fixtures/: every file under rejected/<rule>/ must fail with
# that rule, and accepted/ (the control) must lint clean. The fixtures are in `excluded`, so the
# regular lint skips them and this target names each file.
LINT_FIXTURE := swiftlint lint --quiet --no-cache --strict --config .swiftlint.yml

.PHONY: lint-rules
lint-rules: siblings ## The kit's custom SwiftLint rules reject their fixtures and accept the control
	$(LINT_FIXTURE) lint-fixtures/accepted/*.swift
	@set -e; for fixture in lint-fixtures/rejected/*/*.swift; do \
		rule=$$(basename "$$(dirname "$$fixture")"); \
		if out=$$($(LINT_FIXTURE) "$$fixture" 2>&1); then \
			echo "accepted a rejected fixture: $$fixture ($$rule)" >&2; exit 1; fi; \
		printf '%s\n' "$$out" | grep -q "($$rule)" || \
			{ echo "$$fixture failed, but not with $$rule:" >&2; printf '%s\n' "$$out" >&2; exit 1; }; \
		echo "rejected as expected: $$fixture ($$rule)"; \
	done

.PHONY: test
test: siblings ## Swift package tests, incl. generated-file freshness (needs cargo for lwy-design-gen)
	cd $(KIT) && swift test

.PHONY: generate
generate: siblings ## Regenerate Tokens.swift, AppIcon.swift, the country table, and the wire contracts from lwy-design
	$(DESIGN_GEN) swift $(KIT)/Sources/LwyDesign/design-tokens/Tokens.swift
	$(DESIGN_GEN) icons-swift $(KIT)/Sources/LwyDesign/design-icons/AppIcon.swift
	$(DESIGN_GEN) countries-swift $(KIT)/Sources/LwyCore/countries/Countries.generated.swift
	$(WIRE_GEN) daemon-swift $(KIT)/Sources/LwyDaemon/DaemonWire.generated.swift
	$(WIRE_GEN) host-swift $(KIT)/Sources/LwyWorkspace/extensions/HostWire.generated.swift
	$(WIRE_GEN) daemon-fixtures $(KIT)/Fixtures/daemon-wire.json
	$(WIRE_GEN) host-fixtures $(KIT)/Fixtures/host-wire.json
	$(WIRE_GEN) offline-cache-swift $(KIT)/Sources/LwyWorkspace/extensions/OfflineCacheWire.generated.swift
	$(WIRE_GEN) offline-cache-fixtures $(KIT)/Fixtures/offline-cache-wire.json

.PHONY: fmt
fmt: siblings ## Format the sources with SwiftFormat
	swiftformat --cache ignore --base-config "$(STANDARDS)/swift/.swiftformat" .

.PHONY: help
help: ## List targets
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk -F':.*?## ' '{printf "  \033[36m%-9s\033[0m %s\n", $$1, $$2}'
