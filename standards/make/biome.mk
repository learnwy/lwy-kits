# Biome and TypeScript self-checks, included by the root Makefile.

node_modules: package.json pnpm-lock.yaml
	$(PNPM) install --frozen-lockfile
	@touch node_modules

# Every rejected tree but fixtures/rejected/biome (whose format.ts is the formatter's rejection)
# and biome-parity (configuration fixtures) is formatted like maintained source.
REJECTED_FORMATTED := $(filter-out fixtures/rejected/biome fixtures/rejected/biome-parity,$(wildcard fixtures/rejected/biome*))

.PHONY: biome-check
biome-check: node_modules ## Biome on the allowed fixtures, then every rejected fixture by its `rejects:` line
	$(BIOME) format --config-path biome fixtures/biome fixtures/biome-tests fixtures/biome-bundle fixtures/biome-imports fixtures/biome-test-import fixtures/biome-api-path $(REJECTED_FORMATTED)
	$(BIOME) lint --error-on-warnings --config-path biome fixtures/biome
	@# The allowed forms, each through the adopter that enables its plugins.
	$(BIOME) lint --error-on-warnings --config-path fixtures/biome-adopter fixtures/biome fixtures/biome-tests
	$(BIOME) lint --error-on-warnings --config-path fixtures/biome-bundle-adopter fixtures/biome-bundle
	$(BIOME) lint --error-on-warnings --config-path fixtures/biome-imports-adopter fixtures/biome-imports
	$(BIOME) lint --error-on-warnings --config-path fixtures/biome-test-import-adopter fixtures/biome-test-import
	$(BIOME) lint --error-on-warnings --config-path fixtures/biome-api-path-adopter fixtures/biome-api-path
	node biome/fixtures-test.mjs $(BIOME)

.PHONY: biome-parity-check
biome-parity-check: ## The Biome plugin parity check (biome/required-plugins.txt) against its fixtures
	biome/plugins-test.sh

.PHONY: tsconfig-check
tsconfig-check: node_modules ## Type-check the TypeScript fixtures with the base tsconfig
	$(TSC) -p fixtures/tsconfig
	$(call reject,$(TSC) -p fixtures/rejected/tsconfig,tsc TS5097 .ts import extension)
