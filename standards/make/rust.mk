# Rust self-checks, included by the root Makefile.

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
	$(call reject,cd fixtures/rejected/rust-mod-layout && cargo clippy --quiet -- -D warnings,clippy mod_module_files)
	cd fixtures/rust && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet --all-targets -- -D warnings
	$(call reject,cd fixtures/rejected/rust-ambient && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet -- -D warnings,clippy disallowed_methods)
	$(call reject,cd fixtures/rejected/rust-spawn && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet -- -D warnings,clippy disallowed_methods (raw subprocess))
	$(call reject,cd fixtures/rejected/rust-exit && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet -- -D warnings,clippy disallowed_methods (process exit))
	$(call reject,cd fixtures/rejected/rust-lock && CLIPPY_CONF_DIR=$(CURDIR)/rust cargo clippy --quiet -- -D warnings,clippy disallowed_methods (hand-rolled file lock))
	@# Every `allow-invalid = true` path resolves and fires (a typo there is otherwise inert).
	rust/allow-invalid-test.sh
	@# The one-shot snake_case migration stays dry-run, idempotent, and collision-safe.
	rust/rename-module-files-test.sh
	@# The convention's own fixtures stay snake_case, and the naming ratchet works.
	rust/file-names-check.sh $(CURDIR)
	rust/file-names-test.sh
