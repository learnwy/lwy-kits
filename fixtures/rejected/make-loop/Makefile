# Rejected fixture for make/loop-check.sh: each recipe loop below passes when an iteration
# fails (Make 3.81 ignores .SHELLFLAGS), so the check names every one.
.SHELLFLAGS := -eu -o pipefail -c
ITEMS := a b

.PHONY: one-line split exit-zero
one-line:
	@for item in $(ITEMS); do test "$$item" = b; done

split:
	@for item in $(ITEMS); do \
		echo "$$item"; \
		false; \
	done

exit-zero:
	@for item in $(ITEMS); do echo "$$item" || exit 0; done
