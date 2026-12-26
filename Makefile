.PHONY: help build test lint dist

help: ## List available targets
	@grep -E '^[a-z-]+:.*## ' $(MAKEFILE_LIST) | awk -F':.*## ' '{printf "  %-8s %s\n", $$1, $$2}'

build: ## Build the debug binary
	cargo build

test: ## Run all tests
	cargo test
	scripts/test-install.sh

lint: ## Check formatting and lint rules
	cargo fmt --check
	cargo clippy --all-targets -- -D warnings

dist: ## Build the files of a release into dist/, needs VERSION=1.2.3
	test -n "$(VERSION)"
	REQMD_VERSION=$(VERSION) cargo build --release --locked --target x86_64-unknown-linux-musl
	mkdir -p dist
	cp target/x86_64-unknown-linux-musl/release/reqmd dist/reqmd-linux-x86_64
	cd dist && sha256sum reqmd-linux-x86_64 > reqmd-linux-x86_64.sha256
	cp scripts/install.sh dist/
	test "$$(dist/reqmd-linux-x86_64 --version)" = "reqmd $(VERSION)"
