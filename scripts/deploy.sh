#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

WASM_DIR="$ROOT/target/wasm32v1-none/release"

wasm_hash() { sha256sum "$WASM_DIR/$1.wasm" | cut -d' ' -f1; }

previous() {
  [[ -f "$DEPLOYMENT" ]] && jq -r ".$1 // empty" "$DEPLOYMENT" || true
}

deploy_contract() {
  local wasm="$1"
  shift
  stellar contract deploy --wasm "$WASM_DIR/$wasm.wasm" --network "$NETWORK" \
    --source "$DEPLOYER" -- "$@"
}

market_config() {
  jq -nc --arg usdc "$1" --arg xlm "$2" --arg wasm "$3" \
    --arg primary "$REFLECTOR_ID" --arg secondary "$REDSTONE_ID" '{
      usdc: $usdc,
      xlm: $xlm,
      option_token_wasm: $wasm,
      primary_oracle: $primary,
      primary_asset: "XLM",
      secondary_oracle: $secondary,
      secondary_feed: "XLM",
      secondary_decimals: 8,
      max_primary_age: 900,
      max_secondary_age: 86400,
      max_deviation_bps: 300,
      min_expiry_delay: 300
    }'
}

require_tools
ensure_identity "$DEPLOYER"

token_hash="$(wasm_hash option_token)"
usdc_hash="$(wasm_hash mock_usdc)"
market_hash="$(wasm_hash options_market)"
xlm="$(stellar contract id asset --asset native --network "$NETWORK")"

if [[ "$(previous optionTokenWasmHash)" != "$token_hash" ]]; then
  log "Uploading option token Wasm"
  stellar contract upload --wasm "$WASM_DIR/option_token.wasm" --network "$NETWORK" \
    --source "$DEPLOYER" >/dev/null
fi

usdc="$(previous mockUsdc)"
if [[ -z "$usdc" || "$(previous mockUsdcWasmHash)" != "$usdc_hash" ]]; then
  log "Deploying mock USDC"
  usdc="$(deploy_contract mock_usdc)"
fi

config="$(market_config "$usdc" "$xlm" "$token_hash")"
market="$(previous market)"
if [[ -z "$market" || "$(previous marketWasmHash)" != "$market_hash" ||
  "$(previous config | jq -cS . 2>/dev/null)" != "$(jq -cS . <<<"$config")" ]]; then
  log "Deploying options market"
  market="$(deploy_contract options_market --config "$config")"
fi

mkdir -p "$(dirname "$DEPLOYMENT")"
jq -n --arg market "$market" --arg marketHash "$market_hash" --arg tokenHash "$token_hash" \
  --arg usdc "$usdc" --arg usdcHash "$usdc_hash" --arg xlm "$xlm" \
  --arg reflector "$REFLECTOR_ID" --arg redstone "$REDSTONE_ID" --argjson config "$config" '{
    network: "testnet",
    market: $market,
    marketWasmHash: $marketHash,
    optionTokenWasmHash: $tokenHash,
    mockUsdc: $usdc,
    mockUsdcWasmHash: $usdcHash,
    xlm: $xlm,
    reflector: $reflector,
    redstone: $redstone,
    config: $config
  }' >"$DEPLOYMENT.tmp"
mv "$DEPLOYMENT.tmp" "$DEPLOYMENT"
cat "$DEPLOYMENT"
