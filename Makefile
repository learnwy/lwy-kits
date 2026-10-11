# lwy-apple gates. SwiftFormat and SwiftLint settings come from lwy-standards, and the generated
# design files from lwy-design; both are mounted next to this repository (../standards, ../design).

SHELL := /bin/bash
.SHELLFLAGS := -eu -o pipefail -c
.DEFAULT_GOAL := help

KIT := LwyKit
STANDARDS := $(abspath $(CURDIR)/../standards)
DESIGN := $(abspath $(CURDIR)/../design)
DESIGN_GEN := cargo run --quiet --manifest-path "$(DESIGN)/Cargo.toml" --bin lwy-design-gen --

.PHONY: siblings
siblings:
	@test -f "$(STANDARDS)/swift/.swiftformat" || { \
		echo "lwy-standards not found at $(STANDARDS): check out libs/standards next to libs/apple" >&2; \
		exit 1; }
	@test -f "$(DESIGN)/Cargo.toml" || { \
		echo "lwy-design not found at $(DESIGN): check out libs/design next to libs/apple" >&2; \
		exit 1; }

.PHONY: check
check: editorconfig lint test ## .editorconfig parity, SwiftFormat lint, SwiftLint strict, then the package tests

.PHONY: editorconfig
editorconfig: siblings ## The repository's .editorconfig equals lwy-standards' copy
	diff .editorconfig "$(STANDARDS)/editorconfig/.editorconfig"

.PHONY: lint
lint: siblings ## SwiftFormat (--lint) and SwiftLint (--strict) with the lwy-standards configurations
	swiftformat --lint --cache ignore --base-config "$(STANDARDS)/swift/.swiftformat" .
	swiftlint lint --quiet --no-cache --strict --baseline .swiftlint-baseline.json

.PHONY: test
test: siblings ## Swift package tests, incl. generated-file freshness (needs cargo for lwy-design-gen)
	cd $(KIT) && swift test

.PHONY: generate
generate: siblings ## Regenerate Tokens.swift and AppIcon.swift from lwy-design
	$(DESIGN_GEN) swift $(KIT)/Sources/LwyDesign/design-tokens/Tokens.swift
	$(DESIGN_GEN) icons-swift $(KIT)/Sources/LwyDesign/design-icons/AppIcon.swift

.PHONY: fmt
fmt: siblings ## Format the sources with SwiftFormat
	swiftformat --cache ignore --base-config "$(STANDARDS)/swift/.swiftformat" .

.PHONY: help
help: ## List targets
	@grep -hE '^[a-z-]+:.*?## ' $(MAKEFILE_LIST) \
		| awk -F':.*?## ' '{printf "  \033[36m%-9s\033[0m %s\n", $$1, $$2}'
