# SorobanScope contracts - developer tasks
#
# Prerequisites: Rust (stable), the `wasm32v1-none` target and the Stellar CLI
# (>= 30.0.0). Run `make` with no target to see the full list.

SHELL := /bin/bash
NETWORK ?= testnet
WASM_DIR := target/wasm32v1-none/release
DEPLOYMENTS := deployments/$(NETWORK).json

# Sibling repositories that consume the generated TypeScript bindings.
API_REPO ?= ../sorobanscope-api
WEB_REPO ?= ../sorobanscope-web

.DEFAULT_GOAL := help
.PHONY: help build test fmt fmt-check lint clippy clean deploy-testnet bindings

help: ## Show this help
	@grep -E '^[a-zA-Z_-]+:.*?## .*$$' $(MAKEFILE_LIST) \
		| awk 'BEGIN {FS = ":.*?## "}; {printf "  \033[36m%-16s\033[0m %s\n", $$1, $$2}'

build: ## Build optimized Wasm for every contract
	stellar contract build

test: ## Run the contract unit tests
	cargo test

fmt: ## Format all Rust sources
	cargo fmt --all

fmt-check: ## Verify formatting without writing
	cargo fmt --all -- --check

lint: ## Run clippy with warnings denied
	cargo clippy --all-targets --all-features -- -D warnings

clippy: lint ## Alias for lint

clean: ## Remove build artifacts
	cargo clean

deploy-testnet: ## Deploy + initialize contracts on testnet, write deployments/testnet.json
	NETWORK=$(NETWORK) ./scripts/deploy-testnet.sh

bindings: ## Generate TypeScript bindings into the api and web repos
	@test -f $(DEPLOYMENTS) || { echo "error: $(DEPLOYMENTS) not found; run 'make deploy-testnet' first"; exit 1; }
	@node -e "const d=require('./$(DEPLOYMENTS)'); for (const [name, c] of Object.entries(d.contracts)) console.log(name + ' ' + c.contract_id);" | while read -r name id; do \
		echo "→ stellar contract bindings typescript: $$name ($$id)"; \
		stellar contract bindings typescript --network $(NETWORK) --contract-id "$$id" --output-dir "$(API_REPO)/src/bindings/$$name" --overwrite; \
		stellar contract bindings typescript --network $(NETWORK) --contract-id "$$id" --output-dir "$(WEB_REPO)/src/bindings/$$name" --overwrite; \
	done
