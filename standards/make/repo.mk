# Repository-level self-checks (file length, folder layout, make loops, lockfile, versions, CI,
# release, editorconfig), included by the root Makefile.

.PHONY: file-length-check
file-length-check: ## The 400-line checker against fixture repositories, then on this repository
	file-length/test.sh
	file-length/check.sh

.PHONY: folder-layout-check
folder-layout-check: ## The at-most-8-files-per-folder checker against fixture repositories, then on this repository
	folder-layout/test.sh
	folder-layout/check.sh

.PHONY: portable-paths-check
portable-paths-check: ## The portable-paths checker against fixture repositories, then on this repository
	portable-paths/test.sh
	portable-paths/check.sh

.PHONY: make-loop-check
make-loop-check: ## The recipe-loop lint against its fixtures, then on every included Makefile
	make/test.sh
	make/loop-check.sh $(MAKEFILE_LIST)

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

.PHONY: public-terms-check
public-terms-check: ## The public-terms scanner fixtures and pattern precedence tests
	public-terms/test.sh
