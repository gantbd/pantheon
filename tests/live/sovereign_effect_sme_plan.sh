#!/bin/sh
set -eu

repo=$(CDPATH= cd -- "$(dirname -- "$0")/../.." && pwd -P)
workspace=$(CDPATH= cd -- "$repo/.." && pwd -P)
scratch=$(mktemp -d /tmp/pantheon-sovereign-effect-sme.XXXXXX)
workbench=${PANTHEON_BIN:-"$repo/target/debug/pantheon"}
fixture="$repo/tests/live/j1_uadd_sme_plan_fixture.exs"
request="$repo/design/requests/sovereign-effect-settlement.sme-plan.json"
pid=

cleanup() {
  if [ -n "$pid" ] && kill -0 "$pid" 2>/dev/null; then
    kill "$pid" 2>/dev/null || true
    wait "$pid" 2>/dev/null || true
  fi
  rm -rf "$scratch"
}
trap cleanup EXIT HUP INT TERM

if [ ! -x "$workbench" ]; then
  cargo build --manifest-path "$repo/Cargo.toml" \
    --package pantheon-cli --bin pantheon --locked --offline
fi

(
  cd "$workspace/dendrite"
  PANTHEON_J1_UADD_PORT_FILE="$scratch/port" \
    PANTHEON_J1_UADD_TOKEN_FILE="$scratch/token" \
    MIX_ENV=test mix run "$fixture"
) >"$scratch/dendrite.log" 2>&1 &
pid=$!

attempt=0
while [ ! -s "$scratch/port" ] || [ ! -s "$scratch/token" ]; do
  attempt=$((attempt + 1))
  if ! kill -0 "$pid" 2>/dev/null || [ "$attempt" -ge 200 ]; then
    sed -n '1,160p' "$scratch/dendrite.log" >&2
    echo 'FAIL: authenticated Dendrite fixture did not become ready' >&2
    exit 1
  fi
  sleep 0.025
done

if [ "$(stat -f %Lp "$scratch/token")" != 600 ]; then
  echo 'FAIL: fixture token is not mode 0600' >&2
  exit 1
fi

endpoint="127.0.0.1:$(cat "$scratch/port")"
report=$(
  "$workbench" tellus-sme-plan "$endpoint" "$request" \
    --token-file "$scratch/token"
)

printf '%s' "$report" >"$scratch/report.json"
printf '%s' "$report" | jq -e '
  .version == 1 and
  .peer == "tellus" and
  .capability == "tellus.sme-plan.v1" and
  .status == "review_required" and
  .complete == false and
  .ensemble_question == "do we have the right ensemble?" and
  .lattice.load_id == "pantheon/design/pantheon-concerns" and
  (.roles | length) >= 2 and
  (.roles | length) <= 8 and
  all(.roles[]; (.entries | length) > 0) and
  (.boundary | contains("not stakeholder equity"))
' >/dev/null

roles=$(printf '%s' "$report" | jq -r '[.roles[].role] | join(",")')
orthogonal=$(printf '%s' "$report" | jq -r '.orthogonality.all_orthogonal')
echo "PASS: Pantheon -> authenticated Dendrite sovereign-effect SME plan; roles=$roles; all_orthogonal=$orthogonal; advisory-only"
