# Swift self-checks, included by the root Makefile.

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
