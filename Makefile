.PHONY: help build test lint install

help: ## List available targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-8s %s\n", $$1, $$2}'

build: ## Build the debug binary
	cargo build

test: ## Run all tests
	cargo test

lint: ## Check formatting and lint rules
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

install: lint test ## Install reqmd for the current user, only after lint and tests passed
	cargo install --path . --locked
