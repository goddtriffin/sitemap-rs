$(VERBOSE).SILENT:
.DEFAULT_GOAL := help

ifndef ADMIT
ADMIT := $(shell command -v admit >/dev/null 2>&1 && echo admit)
endif
export ADMIT

# mbx (https://github.com/jdx/mr-boxington) is a shared Cargo build cache: a new worktree reuses the crates other worktrees built.
# When its cargo shim is installed (`mbx setup`; it need not be on your PATH) recipes put it first on PATH; otherwise nothing
# changes. `target` then is a symlink. Bypass once: `MBX_SHIM= make test`. Before removing a worktree: `mbx clean <worktree>`
# (`cargo clean` only removes the link). Benchmarks and publishing run plain cargo (NO_MBX), sub-makes included.
ifeq ($(origin MBX_SHIM),undefined)
MBX_SHIM := $(shell for d in "$$HOME/Library/Application Support/mbx/bin" "$${XDG_DATA_HOME:-$$HOME/.local/share}/mbx/bin"; do \
	[ -x "$$d/cargo" ] && { [ -x "$$(head -n 1 "$$d/mbx-target" 2>/dev/null)" ] || command -v mbx >/dev/null 2>&1; } && { echo "$$d"; break; }; done)
endif
# A parent make may already have put the shim on PATH ($(if): an empty shim would strip every colon).
PATH_PLAIN := $(if $(MBX_SHIM),$(subst $(MBX_SHIM):,,$(PATH)),$(PATH))
ifneq ($(MBX_SHIM),)
export PATH := $(MBX_SHIM):$(PATH)
endif
NO_MBX := bench bench_save_baseline bench_compare publish_dry_run
$(NO_MBX): export PATH := $(PATH_PLAIN)
$(NO_MBX): export MBX_SHIM :=

# name of the saved benchmark baseline to save to / compare against
BASELINE ?= main

.PHONY: help
help: # Prints out help
	@IFS=$$'\n' ; \
	help_lines=(`fgrep -h "##" $(MAKEFILE_LIST) | fgrep -v fgrep | sed -e 's/\\$$//' | sed -e 's/##/:/'`); \
	printf "%-30s %s\n" "target" "help" ; \
	printf "%-30s %s\n" "------" "----" ; \
	for help_line in $${help_lines[@]}; do \
			IFS=$$':' ; \
			help_split=($$help_line) ; \
			help_command=`echo $${help_split[0]} | sed -e 's/^ *//' -e 's/ *$$//'` ; \
			help_info=`echo $${help_split[2]} | sed -e 's/^ *//' -e 's/ *$$//'` ; \
			printf '\033[36m'; \
			printf "%-30s %s" $$help_command ; \
			printf '\033[0m'; \
			printf "%s\n" $$help_info; \
	done
	@echo

.PHONY: lint
lint: ## lints the codebase
	cargo fmt

.PHONY: test
test: ## runs tests
	cargo fmt --check
	$(ADMIT) cargo check
	$(ADMIT) cargo clippy --workspace --all-targets --all-features -- -D warnings
	$(ADMIT) cargo test
	RUSTDOCFLAGS="-D warnings" $(ADMIT) cargo doc --no-deps

.PHONY: fix
fix: ## fixes the codebase
	$(ADMIT) cargo fix --allow-dirty --allow-staged
	$(ADMIT) cargo clippy --workspace --all-targets --all-features --fix --allow-dirty --allow-staged

.PHONY: bench
bench: ## runs benchmarks (timing and allocations)
	$(ADMIT) cargo bench --bench sitemap
	$(ADMIT) cargo bench --bench alloc

.PHONY: bench_save_baseline
bench_save_baseline: ## runs benchmarks and saves them as baseline $(BASELINE)
	$(ADMIT) cargo bench --bench sitemap -- --save-baseline $(BASELINE)
	$(ADMIT) cargo bench --bench alloc | tee target/alloc-$(BASELINE).txt

.PHONY: bench_compare
bench_compare: ## runs benchmarks and compares them against baseline $(BASELINE)
	$(ADMIT) cargo bench --bench sitemap -- --baseline $(BASELINE)
	$(ADMIT) cargo bench --bench alloc > target/alloc-current.txt
	diff target/alloc-$(BASELINE).txt target/alloc-current.txt && echo "allocations: unchanged" || true

.PHONY: publish_dry_run
publish_dry_run: ## dry run of publishing libraries to crates.io
	$(ADMIT) cargo publish --package sitemap-rs --dry-run
	cargo package --package sitemap-rs --list
