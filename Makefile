SHELL := /usr/bin/env bash
export PATH := $(HOME)/.cargo/bin:$(HOME)/.local/bin:$(PATH)

WASM_DIR := target/wasm32v1-none/release

.PHONY: build build-tokens test test-tokens test-market test-app test-keeper fmt lint \
	bindings deploy seed lifecycle app keeper

build: build-tokens
	stellar contract build --package options-market

build-tokens:
	stellar contract build --package option-token
	stellar contract build --package mock-usdc

test: test-tokens test-market test-app test-keeper

test-tokens:
	cargo test -p option-token -p mock-usdc

test-market: build-tokens
	cargo test -p options-market

test-app: app/node_modules
	cd app && npm test

test-keeper: keeper/node_modules
	cd keeper && npm test

fmt:
	cargo fmt --all

lint: build-tokens
	cargo fmt --all --check
	cargo clippy -p option-token -p mock-usdc --all-targets -- -D warnings
	cargo clippy -p options-market --all-targets -- -D warnings

bindings: build
	./scripts/bindings.sh

deploy: build
	./scripts/deploy.sh

seed:
	./scripts/seed.sh

lifecycle:
	./scripts/lifecycle.sh

app: app/node_modules
	cd app && npm run dev

keeper: keeper/node_modules
	cd keeper && npm start

%/node_modules: %/package-lock.json
	cd $* && npm ci
	touch $@
