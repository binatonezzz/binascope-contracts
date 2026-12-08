#!/usr/bin/env bash
#
# Deploy and initialize the SorobanScope contracts on a Stellar network
# (testnet by default) and write the resulting contract IDs to
# deployments/<network>.json.
#
# The script is idempotent: re-running it reuses any contract IDs already
# recorded in deployments/<network>.json, skips contracts that are already
# initialized/registered, and only deploys what is missing.
#
# Usage:
#   NETWORK=testnet IDENTITY=sorobanscope-deployer ./scripts/deploy-testnet.sh
set -euo pipefail

NETWORK="${NETWORK:-testnet}"
IDENTITY="${IDENTITY:-sorobanscope-deployer}"
TOKEN_CODE="${TOKEN_CODE:-SST}"

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
cd "$ROOT"

WASM_DIR="target/wasm32v1-none/release"
OUT_DIR="deployments"
OUT_FILE="$OUT_DIR/$NETWORK.json"

log() { printf '\033[1;34m›\033[0m %s\n' "$*" >&2; }
ok()  { printf '\033[1;32m✓\033[0m %s\n' "$*" >&2; }

# jget <dot.path> -> prints the value at the path in OUT_FILE, or nothing.
jget() {
  node -e "
    const fs = require('fs');
    try {
      const d = JSON.parse(fs.readFileSync(process.argv[1], 'utf8'));
      const v = process.argv[2].split('.').reduce((o, k) => (o == null ? o : o[k]), d);
      if (v !== undefined && v !== null) process.stdout.write(String(v));
    } catch (e) {}
  " "$OUT_FILE" "$1"
}

deploy_wasm() { # <wasm-file> -> prints contract id
  stellar contract deploy \
    --wasm "$WASM_DIR/$1" \
    --source-account "$IDENTITY" \
    --network "$NETWORK" \
    --quiet
}

invoke() { # <contract-id> <fn> [args...]
  local id="$1"; shift
  stellar contract invoke \
    --id "$id" \
    --source-account "$IDENTITY" \
    --network "$NETWORK" \
    --quiet \
    -- "$@"
}

invoke_as() { # <identity> <contract-id> <fn> [args...]
  local src="$1" id="$2"; shift 2
  stellar contract invoke \
    --id "$id" \
    --source-account "$src" \
    --network "$NETWORK" \
    --quiet \
    -- "$@"
}

wasm_hash() { # <wasm-file> -> sha256 hex (the Soroban contract code hash)
  shasum -a 256 "$WASM_DIR/$1" | awk '{print $1}'
}

ensure_deployed() { # <json-key> <wasm-file> -> prints contract id (reuses existing)
  local key="$1" wasm="$2" id
  id="$(jget "contracts.$key.contract_id")"
  if [ -n "$id" ]; then
    log "Reusing deployed $key ($id)"
  else
    log "Deploying $key"
    id="$(deploy_wasm "$wasm")"
    ok "$key: $id"
  fi
  printf '%s' "$id"
}

# ---------------------------------------------------------------------------
# 1. Build
# ---------------------------------------------------------------------------
log "Building contracts (stellar contract build)"
stellar contract build >/dev/null
ok "Wasm built into $WASM_DIR"

# ---------------------------------------------------------------------------
# 2. Deployer identity
# ---------------------------------------------------------------------------
if stellar keys address "$IDENTITY" >/dev/null 2>&1; then
  log "Reusing identity '$IDENTITY'"
else
  log "Creating + friendbot-funding identity '$IDENTITY'"
  stellar keys generate "$IDENTITY" --network "$NETWORK" --fund
fi
DEPLOYER="$(stellar keys address "$IDENTITY")"
ok "Deployer: $DEPLOYER"

# A second funded account used purely as a demo token holder. The SAC forbids
# minting to the issuer, so the holder (not the deployer/issuer) is the mint
# recipient for the token-events demo.
HOLDER_IDENTITY="${HOLDER_IDENTITY:-sorobanscope-holder}"
if stellar keys address "$HOLDER_IDENTITY" >/dev/null 2>&1; then
  log "Reusing identity '$HOLDER_IDENTITY'"
else
  log "Creating + friendbot-funding identity '$HOLDER_IDENTITY'"
  stellar keys generate "$HOLDER_IDENTITY" --network "$NETWORK" --fund
fi
HOLDER="$(stellar keys address "$HOLDER_IDENTITY")"
ok "Demo holder: $HOLDER"

# ---------------------------------------------------------------------------
# 3. Test asset (Stellar Asset Contract) used by token-events.
#    The issuer is the deployer, which makes the deployer the SAC admin so the
#    token-events `mint` call can forward to it (the deployer signs the
#    transaction, so its `require_auth` is satisfied at any nesting level).
# ---------------------------------------------------------------------------
TOKEN_ID="$(jget contracts.token_events.token_contract_id)"
if [ -z "$TOKEN_ID" ]; then
  log "Deploying test SAC token '$TOKEN_CODE:$DEPLOYER'"
  set +e
  TOKEN_ID="$(stellar contract asset deploy \
    --asset "$TOKEN_CODE:$DEPLOYER" \
    --source-account "$IDENTITY" \
    --network "$NETWORK" --quiet 2>/dev/null)"
  rc=$?
  set -e
  if [ "$rc" -ne 0 ] || [ -z "$TOKEN_ID" ]; then
    # Already deployed under this issuer: derive the deterministic id.
    TOKEN_ID="$(stellar contract id asset --asset "$TOKEN_CODE:$DEPLOYER" --network "$NETWORK")"
  fi
fi
ok "Token: $TOKEN_ID"

# ---------------------------------------------------------------------------
# 4. Deploy contracts
# ---------------------------------------------------------------------------
REGISTRY_ID="$(ensure_deployed registry sorobanscope_registry.wasm)"
COUNTER_ID="$(ensure_deployed counter sorobanscope_counter.wasm)"
TOKEN_EVENTS_ID="$(ensure_deployed token_events sorobanscope_token_events.wasm)"

# ---------------------------------------------------------------------------
# 5. Initialize (idempotent: probe the `admin` view first)
# ---------------------------------------------------------------------------
if ! invoke "$REGISTRY_ID" admin >/dev/null 2>&1; then
  log "Initializing registry (admin=$DEPLOYER, free registration)"
  # `fee_token` is an `Option<Address>`, which the CLI parses as JSON, so the
  # address is passed as a JSON-encoded string.
  invoke "$REGISTRY_ID" initialize \
    --admin "$DEPLOYER" \
    --fee_token "\"$TOKEN_ID\"" \
    --fee_amount 0 >/dev/null
  ok "registry initialized"
else
  log "Registry already initialized"
fi

if ! invoke "$TOKEN_EVENTS_ID" admin >/dev/null 2>&1; then
  log "Initializing token-events"
  invoke "$TOKEN_EVENTS_ID" initialize \
    --admin "$DEPLOYER" \
    --token "$TOKEN_ID" >/dev/null
  ok "token-events initialized"
else
  log "token-events already initialized"
fi

# ---------------------------------------------------------------------------
# 6. Register the example contracts for indexing (skip if already recorded)
# ---------------------------------------------------------------------------
if [ -z "$(jget contracts.counter.entry_id)" ]; then
  log "Registering counter in the registry"
  ENTRY_COUNTER="$(invoke "$REGISTRY_ID" register \
    --owner "$DEPLOYER" \
    --contract_id "$COUNTER_ID" \
    --name "SorobanScope Counter" \
    --source_url "https://github.com/sorobanscope/sorobanscope-contracts/tree/main/contracts/examples/counter" \
    --wasm_hash "$(wasm_hash sorobanscope_counter.wasm)")"
  ok "counter registered (entry $ENTRY_COUNTER)"
else
  log "counter already registered"
fi

if [ -z "$(jget contracts.token_events.entry_id)" ]; then
  log "Registering token-events in the registry"
  ENTRY_TOKEN_EVENTS="$(invoke "$REGISTRY_ID" register \
    --owner "$DEPLOYER" \
    --contract_id "$TOKEN_EVENTS_ID" \
    --name "SorobanScope Token Events" \
    --source_url "https://github.com/sorobanscope/sorobanscope-contracts/tree/main/contracts/examples/token-events" \
    --wasm_hash "$(wasm_hash sorobanscope_token_events.wasm)")"
  ok "token-events registered (entry $ENTRY_TOKEN_EVENTS)"
else
  log "token-events already registered"
fi

# ---------------------------------------------------------------------------
# 7. Trigger a few events so the indexer/decoder has something to show
# ---------------------------------------------------------------------------
log "Triggering example events"
invoke "$COUNTER_ID" increment >/dev/null
invoke "$COUNTER_ID" increment_by --by 41 >/dev/null
invoke "$COUNTER_ID" set_label --label "sorobanscope-demo" >/dev/null

# SAC token flow. A classic-asset SAC requires account holders to trust the
# asset, and it forbids minting to the issuer, so:
#   1. the demo holder trusts the asset,
#   2. the admin (deployer) mints to the holder,
#   3. the holder transfers to the token-events *contract* (contracts need no
#      trustline), and burns the rest.
# Each step needs the acting account's signature, so `transfer`/`burn` sign
# with the holder.
log "Funding demo holder + trusting the test asset"
stellar tx new change-trust \
  --source-account "$HOLDER_IDENTITY" \
  --line "$TOKEN_CODE:$DEPLOYER" \
  --network "$NETWORK" --quiet >/dev/null

invoke "$TOKEN_EVENTS_ID" mint --to "$HOLDER" --amount 1000 >/dev/null
invoke_as "$HOLDER_IDENTITY" "$TOKEN_EVENTS_ID" transfer \
  --from "$HOLDER" --to "$TOKEN_EVENTS_ID" --amount 250 >/dev/null
invoke_as "$HOLDER_IDENTITY" "$TOKEN_EVENTS_ID" burn \
  --from "$HOLDER" --amount 100 >/dev/null

invoke "$TOKEN_EVENTS_ID" emit_demo --actor "$DEPLOYER" --note "hello sorobanscope" >/dev/null
ok "example events emitted"

# ---------------------------------------------------------------------------
# 8. Write deployments/<network>.json
#    Values are resolved before the redirection truncates the file.
# ---------------------------------------------------------------------------
COUNTER_ENTRY_ID="${ENTRY_COUNTER:-$(jget contracts.counter.entry_id)}"
TOKEN_EVENTS_ENTRY_ID="${ENTRY_TOKEN_EVENTS:-$(jget contracts.token_events.entry_id)}"

mkdir -p "$OUT_DIR"
cat > "$OUT_FILE" <<JSON
{
  "network": "$NETWORK",
  "network_passphrase": "Test SDF Network ; September 2015",
  "rpc_url": "https://soroban-testnet.stellar.org",
  "explorer_base_url": "https://stellar.expert/explorer/testnet",
  "deployed_at": "$(date -u +%Y-%m-%dT%H:%M:%SZ)",
  "deployer": "$DEPLOYER",
  "demo_holder": "$HOLDER",
  "token_code": "$TOKEN_CODE",
  "contracts": {
    "registry": {
      "contract_id": "$REGISTRY_ID",
      "wasm_hash": "$(wasm_hash sorobanscope_registry.wasm)"
    },
    "counter": {
      "contract_id": "$COUNTER_ID",
      "wasm_hash": "$(wasm_hash sorobanscope_counter.wasm)",
      "entry_id": $COUNTER_ENTRY_ID
    },
    "token_events": {
      "contract_id": "$TOKEN_EVENTS_ID",
      "wasm_hash": "$(wasm_hash sorobanscope_token_events.wasm)",
      "admin": "$DEPLOYER",
      "token_contract_id": "$TOKEN_ID",
      "entry_id": $TOKEN_EVENTS_ENTRY_ID
    }
  }
}
JSON

ok "Wrote $OUT_FILE"
cat "$OUT_FILE"
