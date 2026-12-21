# Computing Near-Future Expiry Ledger for Testnet Testing

## Overview

Since `expiry_ledger` is **ledger-sequence-based** (not wall-clock), testing expiry-related behavior (`is_expired()`, recovery-address fallback) quickly on testnet requires knowing the current ledger and Stellar's ~5-second close time to pick a suitably near expiry for fast test iteration.

**Formula:** `expiry_ledger = current_ledger + N`, where `N = desired_wait_seconds / ~5` (the average testnet ledger close time). For example, a 60-second wait needs `N = 60 / 5 = 12` ledgers.

> **Contract reference:** the expiry check lives in `contracts/ephemeral_account/src/lib.rs` (`is_expired()` compares `env.ledger().sequence()` against the stored `expiry_ledger`). For an end-to-end walkthrough of expiry and recovery, see `testnet/examples/expiry-and-recovery.md`.

## Key Concepts

### Ledger Sequence vs Time
- **Ledger**: Monotonically increasing integer (1, 2, 3...)
- **Close Time**: ~5 seconds per ledger on testnet
- **No wall-clock dependency**: Contracts use `env.ledger().sequence()` not `env.ledger().timestamp()`

### Why This Matters for Testing
- Setting `expiry_ledger = current + 100` ≈ 8 minutes
- Setting `expiry_ledger = current + 600` ≈ 50 minutes
- Setting `expiry_ledger = current + 17280` ≈ 24 hours

---

## Computing Expiry Ledger

### Step 1: Get Current Ledger

```bash
# Via stellar-cli
CURRENT_LEDGER=$(stellar network current-ledger --rpc-url https://soroban-testnet.stellar.org)

# Via RPC directly
curl -X POST https://soroban-testnet.stellar.org \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger"}'
```

### Step 2: Calculate Target Expiry

`N = desired_wait_seconds / 5` (rounded up). The values below are precomputed for common windows:

```bash
# For fast iteration (5-10 minutes)
EXPIRY_5MIN=$((CURRENT_LEDGER + 60))      # ~5 minutes
EXPIRY_10MIN=$((CURRENT_LEDGER + 120))    # ~10 minutes
EXPIRY_30MIN=$((CURRENT_LEDGER + 360))    # ~30 minutes

# For overnight testing
EXPIRY_1HR=$((CURRENT_LEDGER + 720))      # ~1 hour
EXPIRY_4HR=$((CURRENT_LEDGER + 2880))     # ~4 hours

# For day+ testing
EXPIRY_1DAY=$((CURRENT_LEDGER + 17280))   # ~24 hours
EXPIRY_1WEEK=$((CURRENT_LEDGER + 120960)) # ~7 days
```

### Step 3: Use in Initialize

```bash
# Initialize ephemeral account with computed expiry
stellar contract invoke \
  --id <EPHEMERAL_ACCOUNT_ID> \
  --network testnet \
  --source testnet-deployer \
  -- \
  initialize \
  --creator <CREATOR> \
  --expiry_ledger $EXPIRY_10MIN \
  --recovery_address <RECOVERY> \
  --authorized_controller <SWEEP_CONTROLLER_ID> \
  --admin <ADMIN>
```

---

## Worked Example

### Scenario: Test Expiry Flow in ~60 Seconds

```bash
# 1. Get current ledger (assume 1234567)
CURRENT_LEDGER=1234567

# 2. Compute ~60-second expiry (60 s / 5 s = 12 ledgers)
EXPIRY=$((1234567 + 12))
# EXPIRY = 1234579

# 3. Initialize account
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source testnet-deployer \
  -- \
  initialize \
  --creator GAAAA... \
  --expiry_ledger 1234579 \
  --recovery_address GBBBB... \
  --authorized_controller <SWEEP_CTRL_ID> \
  --admin GCCCC...

# 4. Record payment
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source testnet-watcher \
  -- \
  record_payment \
  --amount 100000000 \
  --asset <USDC_ID>

# 5. Verify not expired immediately
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source testnet-investigator \
  -- \
  is_expired
# Returns: false

# 6. Poll until the ledger passes the expiry
while true; do
  LATEST=$(curl -s -X POST https://soroban-testnet.stellar.org \
    -H "Content-Type: application/json" \
    -d '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger"}' | \
    jq -r '.result.sequence')
  echo "latest ledger: $LATEST (expiry: 1234579)"
  [ "$LATEST" -gt 1234579 ] && break
  sleep 5
done

# 7. Verify expired
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source testnet-investigator \
  -- \
  is_expired
# Returns: true

# 8. Exercise expire() (anyone may call) — funds go to recovery_address
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source testnet-investigator \
  -- \
  expire

# 9. Or exercise the recovery-address fallback via recover()
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source <RECOVERY_SECRET> \
  -- \
  recover \
  --caller <RECOVERY_ADDRESS>
```

For a longer window (e.g. 10 minutes), use `N = 600 / 5 = 120` and `EXPIRY = 1234567 + 120 = 1234687`. See `testnet/examples/expiry-and-recovery.md` for the full end-to-end flow.

---

## Automated Script

Save as `compute-expiry.sh`:

```bash
#!/bin/bash
# compute-expiry.sh - Compute expiry_ledger for testnet testing

set -e

RPC_URL="${RPC_URL:-https://soroban-testnet.stellar.org}"
DURATION_MIN="${1:-10}"  # Default 10 minutes

# Get current ledger
CURRENT_LEDGER=$(curl -s -X POST "$RPC_URL" \
  -H "Content-Type: application/json" \
  -d '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger"}' | \
  jq -r '.result')

if [ -z "$CURRENT_LEDGER" ] || [ "$CURRENT_LEDGER" = "null" ]; then
  echo "Error: Could not fetch current ledger"
  exit 1
fi

# Calculate ledgers to add (5 sec per ledger)
LEDGERS_TO_ADD=$((DURATION_MIN * 60 / 5))
EXPIRY=$((CURRENT_LEDGER + LEDGERS_TO_ADD))

echo "Current ledger: $CURRENT_LEDGER"
echo "Target duration: ${DURATION_MIN} minutes"
echo "Ledgers to add: $LEDGERS_TO_ADD"
echo "Expiry ledger: $EXPIRY"
echo ""
echo "Use in initialize:"
echo "  --expiry_ledger $EXPIRY"
```

Usage:
```bash
chmod +x compute-expiry.sh
./compute-expiry.sh 10      # 10 minutes
./compute-expiry.sh 60      # 1 hour
./compute-expiry.sh 1440    # 24 hours
```

---

## Testing Expiry Edge Cases

### Case 1: Expiry in Past (Should Fail Init)

```bash
# Try initializing with expiry < current
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source testnet-deployer \
  -- \
  initialize \
  --creator <CREATOR> \
  --expiry_ledger $((CURRENT_LEDGER - 1)) \
  --recovery_address <RECOVERY> \
  --authorized_controller <SWEEP_CTRL_ID> \
  --admin <ADMIN>
# Expected: Error::InvalidExpiry
```

### Case 2: Expire Immediately After Init

```bash
# Expiry = current + 1 ledger (~5 seconds)
EXPIRY=$((CURRENT_LEDGER + 1))
# Initialize, wait 10 seconds, test is_expired() → true
```

### Case 3: Recovery Address Fallback

```bash
# 1. Initialize with expiry in 2 minutes
# 2. Record payment
# 3. Wait for expiry
# 4. Call expire() (anyone can call)
# 5. Verify funds go to recovery_address
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source testnet-investigator \
  -- \
  expire
# Should emit AccountExpired with recovery_address
```

### Case 4: Recover vs Expire

```bash
# After expiry, both expire() and recover() work
# expire(): anyone can call
# recover(): only creator OR recovery_address can call (requires auth)

# Test recover by creator
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source <CREATOR_SECRET> \
  -- \
  recover \
  --caller <CREATOR_ADDRESS>

# Test recover by recovery_address
stellar contract invoke \
  --id <EPHEMERAL_ID> \
  --network testnet \
  --source <RECOVERY_SECRET> \
  -- \
  recover \
  --caller <RECOVERY_ADDRESS>
```

---

## Common Pitfalls

| Pitfall | Symptom | Fix |
|---|---|---|
| Using Unix timestamp as expiry_ledger | `InvalidExpiry` or immediate expiry | Use ledger sequence only |
| Forgetting ledger advances during test | Test times out waiting | Use shorter durations (5-10 min) |
| Confusing `timestamp()` with `sequence()` | Contract logic errors | `env.ledger().sequence()` for expiry |
| Not funding recovery_address | `expire()` succeeds but funds stuck | Fund recovery address with XLM for rent |

---

## Local Sandbox Testing (Fastest Iteration)

For instant ledger advancement, use local Soroban sandbox:

```bash
# Start local sandbox (if available)
soroban sandbox start

# Deploy contracts locally
# Initialize with expiry = current + 1
# Advance ledger manually or wait 5s
# Test expiry instantly
```

---

## Related Documentation

- `testnet/examples/expiry-and-recovery.md` - End-to-end expiry and recovery walkthrough
- `contracts/ephemeral_account/src/lib.rs` - `is_expired()`, `expire()`, `recover()` implementation
- `testnet/runbooks/stuck-ephemeral-account.md` - Diagnose stuck accounts
- `testnet/registry/verify-contract-live.md` - Health check `is_expired()`
- `testnet/config/nonce-tracking.md` - SweepController nonce (different concept)
- `docs/api-reference.md` - `initialize`, `is_expired`, `expire`, `recover` APIs

---

## Version History

| Version | Date | Changes |
|---|---|---|
| 1.0 | 2026-09-24 | Initial expiry ledger computation guide |

---

## Quick reference: ledger counts for common test windows

`expiry_ledger` is a **ledger sequence**, not a wall-clock timestamp. With the testnet's ~5-second average close time, a ledger budget of `N` corresponds to roughly `N / 12` minutes (12 ledgers/minute, ~17,280 ledgers/day). Use this table to pick `N` for fast iteration.

| Test window | Ledgers to add (`N`) | Derivation |
|---|---|---|
| 1 minute | 12 | 60 s / 5 s |
| 5 minutes | 60 | 300 s / 5 s |
| 10 minutes | 120 | 600 s / 5 s |
| 1 hour | 720 | 3,600 s / 5 s |
| 1 day | 17,280 | 86,400 s / 5 s |

Copy-paste helper - computes `EXPIRY = current + N` from a duration in minutes (this is a compact variant of `compute-expiry.sh` above, not a replacement for the worked example):

```bash
#!/bin/bash
MINUTES="${1:-10}"
N=$(( MINUTES * 60 / 5 ))   # 12 ledgers per minute at ~5 s close
RPC_URL="${RPC_URL:-https://soroban-testnet.stellar.org}"
CURRENT_LEDGER=$(stellar network current-ledger --rpc-url "$RPC_URL") \
  || { echo "ERROR: could not fetch current ledger"; exit 1; }
EXPIRY=$(( CURRENT_LEDGER + N ))
printf 'current=%s  +%s ledgers (~%s min)  EXPIRY=%s\n' \
  "$CURRENT_LEDGER" "$N" "$MINUTES" "$EXPIRY"
# Pass EXPIRY as --expiry_ledger <EXPIRY> to `initialize`.
```

**Warning - testnet reset and ledger-rate variance.** Stellar testnet is periodically reset, which wipes deployed contracts and restarts the ledger sequence; any hard-coded ledger number (including the worked example above) will go stale after a reset. The ~5-second close time is an *average*: actual ledger rate varies with network load and protocol settings, so `current + N` is an approximation, not a deadline. The longer the window (hours or a day), the more margin you should add, and always re-read the current ledger immediately before `initialize` rather than reusing a cached value. For deterministic ledger advancement, use a local sandbox where you can control the sequence directly.

**Note on `getLatestLedger` response shape.** The JSON-RPC response nests the sequence under `.result.sequence` (e.g. `{"jsonrpc":"2.0","id":1,"result":{"sequence":1234567,...}}`), so parse it with `jq -r '.result.sequence'`. The `compute-expiry.sh` script above uses `.result` directly; if it prints an object instead of a number, switch to `.result.sequence`.
