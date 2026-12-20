#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

generate() {
  local wasm="$1" name="$2" workspace output
  shift 2
  workspace="$(mktemp -d)"
  output="$workspace/bindings"
  stellar contract bindings typescript --overwrite --output-dir "$output" \
    --wasm "$ROOT/target/wasm32v1-none/release/$wasm.wasm"
  local package
  for package in "$@"; do
    mkdir -p "$ROOT/$package/src/contracts"
    cp "$output/src/index.ts" "$ROOT/$package/src/contracts/$name.ts"
  done
  rm -rf "$workspace"
}

require_tools
generate options_market market app keeper
generate mock_usdc mockUsdc app
