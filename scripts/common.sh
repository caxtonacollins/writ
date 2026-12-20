# shellcheck shell=bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
NETWORK=testnet
DEPLOYMENT="$ROOT/deployments/testnet.json"
UNIT=10000000
TICK_SECONDS=300
SUBMIT_ATTEMPTS=6
SUBMIT_RETRY_SECONDS=5

if [[ -f "$ROOT/.env" ]]; then
  set -a
  # shellcheck disable=SC1091
  source "$ROOT/.env"
  set +a
fi

DEPLOYER="${DEPLOYER:-deployer}"
REFLECTOR_ID="${REFLECTOR_ID:-CCYOZJCOPG34LLQQ7N24YXBM7LL62R7ONMZ3G6WZAAYPB5OYKOMJRN63}"
REDSTONE_ID="${REDSTONE_ID:-CBIHT4HVRIT5OMVLSXZ44J2ZAXYBDDGOSCN3LTN2DOC6SWHDS5IP6BK3}"
TX_HASH=""

log() { printf '%s\n' "$*" >&2; }

die() {
  log "error: $*"
  exit 1
}

require_tools() {
  local tool
  for tool in stellar jq; do
    command -v "$tool" >/dev/null || die "$tool is not installed"
  done
}

deployed() {
  [[ -f "$DEPLOYMENT" ]] || die "no deployment found, run 'make deploy' first"
  jq -er ".$1" "$DEPLOYMENT"
}

ensure_identity() {
  stellar keys address "$1" >/dev/null 2>&1 ||
    stellar keys generate "$1" --network "$NETWORK" --fund >&2
}

view() {
  local contract="$1"
  shift
  stellar contract invoke --quiet --id "$contract" --network "$NETWORK" \
    --source "$DEPLOYER" --send=no -- "$@" 2>/dev/null
}

# Submits a transaction, stores its return value in RESULT and its hash in TX_HASH.
# Ids are sequential, so a transaction simulated before another account created a
# series or ask can fail on submission. Those are simulated again; errors raised by
# the contract during simulation are final.
submit() {
  local source="$1" contract="$2" errors attempt
  shift 2
  errors="$(mktemp)"
  for ((attempt = 1; attempt <= SUBMIT_ATTEMPTS; attempt++)); do
    if RESULT="$(stellar contract invoke --id "$contract" --network "$NETWORK" \
      --source "$source" --send=yes -- "$@" 2>"$errors")"; then
      TX_HASH="$(sed -n 's/.*Signing transaction: \([0-9a-f]\{64\}\).*/\1/p' "$errors" | tail -1)"
      rm -f "$errors"
      [[ -n "$TX_HASH" ]] || die "the CLI did not report a transaction hash"
      return 0
    fi
    grep -q 'transaction submission failed' "$errors" || break
    log "Submission of $1 failed, retrying ($attempt)"
    sleep "$SUBMIT_RETRY_SECONDS"
  done
  cat "$errors" >&2
  rm -f "$errors"
  return 1
}

spot_price() {
  view "$REFLECTOR_ID" lastprice --asset '{"Other":"XLM"}' |
    jq -er '(.price | tonumber) / 10000000 | floor'
}

ensure_usdc() {
  local identity="$1" minimum="$2" usdc address balance
  usdc="$(deployed mockUsdc)"
  address="$(stellar keys address "$identity")"
  balance="$(view "$usdc" balance --account "$address" | tr -d '"')"
  if ((balance < minimum)); then
    submit "$identity" "$usdc" faucet --to "$address"
  fi
}
