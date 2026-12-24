#!/usr/bin/env bash
source "$(dirname "${BASH_SOURCE[0]}")/common.sh"

STRIKE_STEP=10000
STRIKE_PERCENTS=(90 100 110)
EXPIRY_DAYS=(14 42)
SIZE=$((50 * UNIT))
VOLATILITY=0.6
DAY=86400
SETTLEMENT_HOUR=$((8 * 3600))

# Black-Scholes value of one option in USDC base units, with a zero interest rate.
reference_price() {
  awk -v kind="$1" -v spot="$2" -v strike="$3" -v seconds="$4" -v vol="$VOLATILITY" -v unit="$UNIT" '
    function cdf(x,    t, tail) {
      if (x < 0) return 1 - cdf(-x)
      t = 1 / (1 + 0.2316419 * x)
      tail = t * (0.319381530 + t * (-0.356563782 + t * (1.781477937 + t * (-1.821255978 + t * 1.330274429))))
      return 1 - exp(-x * x / 2) / 2.506628274631 * tail
    }
    BEGIN {
      s = spot / unit; k = strike / unit
      deviation = vol * sqrt(seconds / 31536000)
      d1 = (log(s / k) + deviation * deviation / 2) / deviation
      d2 = d1 - deviation
      call = s * cdf(d1) - k * cdf(d2)
      value = (kind == "Call") ? call : call - s + k
      price = int(value * unit)
      print (price > 1 ? price : 1)
    }'
}

open_series() {
  local kind="$1" strike="$2" expiry="$3"
  view "$market" list_series --offset 0 --limit 50 |
    jq -r --arg kind "$kind" --arg strike "$strike" --argjson expiry "$expiry" \
      '.[] | select((.kind | tostring | contains($kind)) and .strike == $strike and .expiry == $expiry) | .id'
}

seed_series() {
  local identity="$1" kind="$2" strike="$3" expiry="$4" address id price
  address="$(stellar keys address "$identity")"
  id="$(open_series "$kind" "$strike" "$expiry")"
  if [[ -n "$id" ]]; then
    log "Series $id exists: $kind $strike $expiry"
  else
    submit "$identity" "$market" create_series --kind "$kind" --strike "$strike" --expiry "$expiry"
    id="$RESULT"
  fi
  if [[ "$(view "$market" list_asks --series_id "$id" --offset 0 --limit 1 | jq length)" != 0 ]]; then
    return
  fi
  price="$(reference_price "$kind" "$spot" "$strike" $((expiry - now)))"
  submit "$identity" "$market" write --writer "$address" --series_id "$id" --amount "$SIZE"
  submit "$identity" "$market" post_ask --seller "$address" --series_id "$id" \
    --amount "$SIZE" --price "$price"
  log "Series $id: $kind strike $strike expiry $expiry, ask $price"
}

seed_side() {
  local identity="$1" kind="$2" days percent expiry strike
  ensure_identity "$identity"
  if [[ "$kind" == Put ]]; then
    ensure_usdc "$identity" $((1000 * UNIT))
  fi
  for days in "${EXPIRY_DAYS[@]}"; do
    expiry=$(((now / DAY + days) * DAY + SETTLEMENT_HOUR))
    for percent in "${STRIKE_PERCENTS[@]}"; do
      strike=$((spot * percent / 100 / STRIKE_STEP * STRIKE_STEP))
      seed_series "$identity" "$kind" "$strike" "$expiry"
    done
  done
}

require_tools
market="$(deployed market)"
spot="$(spot_price)"
now="$(date +%s)"
log "Spot: $spot (7 decimals)"

seed_side writ-call-writer Call &
calls=$!
seed_side writ-put-writer Put &
puts=$!
failed=0
wait "$calls" || failed=1
wait "$puts" || failed=1
((failed == 0)) || die "seeding is incomplete, run 'make seed' again to resume"
