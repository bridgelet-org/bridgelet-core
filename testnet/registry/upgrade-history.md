# Testnet Contract Upgrade History

## Overview

`EphemeralAccount` supports an admin-gated `upgrade()` function. Since contracts on testnet may be upgraded in place rather than redeployed under a new ID, this log tracks upgrade events so integrators can correlate behavior changes to specific upgrades rather than assuming a bug.

## Upgrade Log

> **Note**: Bridgelet contracts were deployed to testnet on **2026-10-10T04:38:14Z** (per `deployments/testnet.json`; contract IDs also recorded in `deployment-artifacts/contract-ids.txt`). The tables below are seeded with the initial deployment rows. Append a new row for every subsequent in-place `upgrade()` call.

### EphemeralAccount Upgrades

| Date | Contract ID | Old WASM Hash | New WASM Hash | Reason | Admin | Tx Hash |
|---|---|---|---|---|---|---|
| 2026-10-10T04:38:14Z | CB7Z22TXR6ZKG7MDXIGJL6QVQQ3L3DQOFR6JV325NZK4CTYWFPVZBBP3 | none (initial deploy) | 5e667ea0687341bdccc81538492143b573777dd04b2450cdeb89b02cee62c58e | Initial deployment | GCKGORHRRXLVWDVPR565V6JTMYP43TGH4KH5X7REVW7AL4LMZZLF4PAA | unknown |

### SweepController Upgrades

| Date | Contract ID | Old WASM Hash | New WASM Hash | Reason | Admin | Tx Hash |
|---|---|---|---|---|---|---|
| 2026-10-10T04:38:14Z | See `deployments/testnet.json` / `deployment-artifacts/contract-ids.txt` | unknown (not in deployment record) | unknown (not in deployment record) | Initial deployment | unknown (not in deployment record) | unknown |

### ReserveContract Upgrades

| Date | Contract ID | Old WASM Hash | New WASM Hash | Reason | Admin | Tx Hash |
|---|---|---|---|---|---|---|
| 2026-10-10T04:38:14Z | See `deployments/testnet.json` / `deployment-artifacts/contract-ids.txt` | unknown (not in deployment record) | unknown (not in deployment record) | Initial deployment | unknown (not in deployment record) | unknown |

### AccountFactory Upgrades

| Date | Contract ID | Old WASM Hash | New WASM Hash | Reason | Admin | Tx Hash |
|---|---|---|---|---|---|---|
| 2026-10-10T04:38:14Z | See `deployments/testnet.json` / `deployment-artifacts/contract-ids.txt` | unknown (not in deployment record) | unknown (not in deployment record) | Initial deployment | unknown (not in deployment record) | unknown |

---

## Upgrade Procedure

### Prerequisites
1. New WASM built and uploaded to testnet: `stellar contract upload --wasm <WASM_PATH> --network testnet`
2. Admin identity with sufficient XLM: `stellar keys generate --global testnet-admin`
3. Current contract ID and admin address known

### Upgrade Command

```bash
# Upload new WASM
NEW_WASM_HASH=$(stellar contract upload \
  --wasm target/wasm32-unknown-unknown/release/ephemeral_account.wasm \
  --network testnet \
  --source testnet-admin)

# Upgrade contract (admin must authorize)
stellar contract invoke \
  --id <EPHEMERAL_ACCOUNT_ID> \
  --network testnet \
  --source testnet-admin \
  -- \
  upgrade \
  --new_wasm_hash $NEW_WASM_HASH
```

### Recording the Upgrade

`upgrade()` emits **no contract event**, so the upgrade transaction is the only on-chain record of the change. Record the following immediately after a successful upgrade:

1. **Before the upgrade**, read the contract's current code hash from its instance entry (`executable.wasm_hash`) — see the verification steps below — and note it as the `Old WASM Hash`.
2. **Run the upgrade** (command above) and capture the transaction hash and ledger from the `stellar contract invoke` output.
3. **After the upgrade**, read the instance entry again and confirm `executable.wasm_hash` equals the `New WASM Hash`.
4. **Append a row** to the relevant contract table in the Upgrade Log above (and, if you prefer the extended format, the template at the end of this file), including date, contract ID, old/new WASM hashes, reason, admin address, and tx hash.

```markdown
| 2026-10-10T04:38:14Z | CB7Z... | <old 64-hex> | <new 64-hex> | Fixed reserve reclaim bug | GCKG... | <tx hash> |
```

Cross-references for this procedure:
- [`testnet/registry/wasm-hash-reference.md`](wasm-hash-reference.md) — canonical WASM hash tracking
- [`testnet/runbooks/upgrade-verification.md`](../runbooks/upgrade-verification.md) — post-upgrade verification runbook
- [`testnet/registry/admin-addresses.md`](admin-addresses.md) — admin addresses authorized to call `upgrade()`
- [`testnet/security/admin-key-hygiene.md`](../security/admin-key-hygiene.md) — handling of the admin key used for upgrades

### Verification After Upgrade

See [`testnet/runbooks/upgrade-verification.md`](../runbooks/upgrade-verification.md) for the complete operational runbook on post-upgrade verification, behavioral probes, and state preservation checks.

```bash
# 1. Verify contract still responds
stellar contract invoke --id <ID> --network testnet --source testnet-healthcheck -- get_status

# 2. Verify new behavior (e.g., if bug was fixed)
stellar contract invoke --id <ID> --network testnet --source testnet-healthcheck -- get_info_paginated --params '{"limit": 5, "cursor_index": 4294967295}'

# 3. Check events for upgrade confirmation
# (No native upgrade event emitted; monitor via transaction history)
```

---

## Upgrade Impact Matrix

| Contract | Upgrade Affects | State Preserved | Notes |
|---|---|---|---|
| EphemeralAccount | All functions | Yes (instance storage) | Admin-gated; single instance per account |
| SweepController | All functions | Yes (instance storage) | Creator-gated destination updates; nonce preserved |
| ReserveContract | All functions | Yes (instance storage) | Admin-gated; base_reserve preserved |
| AccountFactory | All functions | Yes (instance storage) | WASM hash updated; existing accounts unaffected |

---

## Integrator Guidance

When a behavior change is observed:

1. **Check this log first** - Correlate date with upgrade
2. **Verify WASM hash** - `stellar contract upload` output vs. this log
3. **Review upgrade reason** - Understand intentional vs. accidental changes
4. **Test against known accounts** - Use `known-test-accounts.md` fixtures
5. **Report discrepancies** - If change not in log, may indicate unauthorized upgrade

---

## Monitoring for Upgrades

### Automated Detection (Future)
```bash
# Monitor for upgrade transactions
# Filter for invoke to contract with fn_name = "upgrade"
curl -X POST https://soroban-testnet.stellar.org \
  -H "Content-Type: application/json" \
  -d '{
    "jsonrpc": "2.0",
    "id": 1,
    "method": "getEvents",
    "params": {
      "startLedger": 1000000,
      "filters": [{
        "type": "contract",
        "contractIds": ["<EPHEMERAL_ACCOUNT_ID>"],
        "topics": []  # No native upgrade event; monitor txs instead
      }]
    }
  }'
```

### Manual Check
```bash
# Get current WASM hash (requires RPC access to contract code)
# Compare with last recorded hash in this log
```

---

## Emergency Rollback

If an upgrade introduces critical bugs:

1. **Build previous known-good WASM**
2. **Upload to testnet** → get new hash
3. **Admin calls `upgrade()` with previous hash**
4. **Record rollback in this log** with reason "Emergency rollback from vX.Y.Z"

> **Note**: Only admin can upgrade. No multi-sig or timelock in current MVP.

---

## Related Documentation

- `testnet/runbooks/upgrade-verification.md` - Operational runbook for verifying upgrades and behavioral probing
- `testnet/registry/contract-status.md` - Current deployment status
- `testnet/registry/admin-addresses.md` - Admin addresses for upgrade auth
- `testnet/registry/verify-contract-live.md` - Post-upgrade health checks
- `testnet/registry/wasm-hash-reference.md` - WASM hash tracking
- `testnet/security/admin-key-hygiene.md` - Admin key handling for upgrade authorization

---

## Version History

| Version | Date | Changes |
|---|---|---|
| 1.0 | 2026-09-24 | Initial upgrade history log template |
| 1.1 | 2026-10-10 | Seeded initial deployment rows from `deployments/testnet.json`; documented recording procedure (no upgrade event emitted) |

---

## Upgrade Event Log Template (Issue #984 Addendum)

Contracts on testnet may be upgraded in place rather than redeployed under a new ID, and `EphemeralAccount` exposes an admin-gated `upgrade(new_wasm_hash)`. Use the table below as the ready-to-use log: append one row for every observed or performed upgrade so integrators can correlate a behavior change to a specific upgrade instead of assuming a regression. The rows marked `EXAMPLE` are illustrative formatting samples only — they are **not real upgrade events** and must not be read as history.

| Date | Contract | Contract ID | Old WASM Hash | New WASM Hash | Reason | Commit | Recorded By |
|---|---|---|---|---|---|---|---|
| YYYY-MM-DD | EphemeralAccount | C... | <old 64-hex> | <new 64-hex> | <why the code changed> | <git SHA> | <github login> |
| EXAMPLE 2026-11-01 (ILLUSTRATIVE, NOT REAL) | EphemeralAccount | CB7Z...EXAMPLE | aaaa... | bbbb... | EXAMPLE: "fix reserve reclaim rounding" | EXAMPLE: deadbeef | ustaxs |
| EXAMPLE 2026-11-05 (ILLUSTRATIVE, NOT REAL) | EphemeralAccount | CB7Z...EXAMPLE | bbbb... | cccc... | EXAMPLE: "gas optimization in sweep" | EXAMPLE: cafebabe | ustaxs |

Baseline: `deployments/testnet.json` records `config.ephemeralAccountWasmHash = 5e667ea0687341bdccc81538492143b573777dd04b2450cdeb89b02cee62c58e` as the initially deployed `EphemeralAccount` WASM (deployedAt `2026-10-10T04:38:14Z`), deployed at contract ID `CB7Z22TXR6ZKG7MDXIGJL6QVQQ3L3DQOFR6JV325NZK4CTYWFPVZBBP3` with admin `GCKGORHRRXLVWDVPR565V6JTMYP43TGH4KH5X7REVW7AL4LMZZLF4PAA`. Use this as the "old hash" for the first upgrade you record if no earlier log entry exists. For `SweepController`, `ReserveContract`, and `AccountFactory`, the deployment record does not include WASM hashes; record them as `unknown (not in deployment record)` rather than guessing.

### Steps to verify an upgrade happened

1. Read the contract's current on-chain code hash from its instance entry and compare it to the recorded `New WASM Hash` (and the baseline above). The instance entry's `executable` field carries the active `wasm_hash`:

```bash
curl -sS https://soroban-testnet.stellar.org \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"getLedgerEntries","params":{"keys":["<BASE64_XDR_OF_CONTRACT_INSTANCE_KEY>"]}}'
# Decode `executable.wasm_hash` from the returned instance entry and compare it
# to the Old/New WASM Hash values in the log.
```

2. Compute/compare the hash of the WASM you believe was deployed; `stellar contract upload` prints the hash of an uploaded WASM:

```bash
stellar contract upload \
  --wasm <WASM_PATH> \
  --network testnet \
  --source testnet-admin
```

3. Correlate with transaction history: `upgrade()` is invoked with `--new_wasm_hash`. Note that **no native upgrade event is emitted**, so `getEvents` topic filters will not surface upgrades; you must inspect `getLedgerEntries` / transaction history (and the `upgrade` invocation arguments) rather than events. Record the tx hash and admin address alongside the WASM hashes.