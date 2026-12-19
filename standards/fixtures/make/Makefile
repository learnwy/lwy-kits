# Control for make/loop-check.sh: every recipe loop stops on failure, and the word `for` outside a
# loop (a comment, a variable, an echo) is not a loop.
ITEMS := a b
FORMAT := for x in y

.PHONY: guarded-set guarded-exit split prose
guarded-set: ## Loop over ITEMS for each target
	@set -e; for item in $(ITEMS); do \
		echo "$$item"; \
	done

guarded-exit:
	@for item in $(ITEMS); do echo "$$item" || exit 1; done

split:
	@set -eu; \
	for item in $(ITEMS); do \
		for inner in 1 2; do echo "$$item$$inner"; done; \
	done

prose:
	@echo "wait for it in a moment"
