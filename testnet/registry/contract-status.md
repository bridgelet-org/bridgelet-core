# Testnet Contract Status Registry

## Overview

This is the canonical quick-reference table for Bridgelet contract deployment status on Stellar Testnet. Updated whenever someone verifies testnet state. Pair with `testnet/registry/last-verified.json` for automated staleness checks.

---

## Contract Deployment Status Table

This is the canonical quick-reference table. It is reconciled with `testnet/docs/overview.md` (supported deployment = `ephemeral_account` + `sweep_controller` only), `testnet/registry/last-verified.json`, `testnet/registry/account-factory-status.md`, and `testnet/registry/reserve-contract-status.md`.

| Contract | Deployed (Y/N) | Contract ID | WASM Hash | Last Verified | One-line caveat |
|---|---|---|---|---|---|
| sweep_controller | Y - supported deployment | `CAJB4RRM5JRPXLITC5JUA7Q3LU2WQJDRPXVKMORXWHJJBPZRYWDJ5V4S` | TBD | 2026-09-24 (stale - predates deployment record; re-verify) | Recommended entry point; real Ed25519 verification with nonce replay protection; initialized unlocked (`authorized_destination = null`). |
| ephemeral_account | Y - supported deployment | `CB7Z22TXR6ZKG7MDXIGJL6QVQQ3L3DQOFR6JV325NZK4CTYWFPVZBBP3` | TBD | 2026-09-24 (stale - predates deployment record; re-verify) | Deployed and initialized per account; route sweeps through `sweep_controller`, never call `sweep()` directly. |
| account_factory | N - ID listed, not part of supported deployment | `CDBY4L3NTLW4OBZZTY73VL3NNWO2AGFFGBRJVDL3IMKDDLFF2W57WK6H` | N/A | 2026-09-24 (do not treat as live) | ID appears in `deployments/testnet.json`, but it is not built by `scripts/build.sh`, not in CI, and not deployed by the tooling; `batch_initialize` drops per-account error detail. |
| reserve_contract | N - ID listed, not part of supported deployment | `CBG3Y4GWFTL4D37JGV2XWAWC7EUQ7XGH4XM3SFLQYYSKPB2IYMAS54HY` | N/A | 2026-09-24 (do not treat as live) | reserve_contract: not deployed, no wiring into ephemeral_account regardless (which uses its own hardcoded `BASE_RESERVE_STROOPS`). |
| shared libs (`bridgelet-shared`, `bridgelet-common`) | N/A - library crates, not deployed | N/A | N/A | N/A | Compiled into the contract WASMs; no standalone testnet deployment exists or is planned. |

> **Legend**: ✅ = Deployed and verified live; ❌ = Not deployed; ⚠️ = Deployed but issues; TBD = To be determined

> **Source-of-truth note**: The committed `deployments/testnet.json` lists IDs for all four contracts, while `testnet/docs/overview.md` and the main README state that only `ephemeral_account` and `sweep_controller` are part of the supported testnet deployment. The two "Y" rows are the supported integration targets; the two "N" rows carry IDs that may be stale, hand-entered, or unusable. The `2026-09-24` timestamps in `last-verified.json` predate the `2026-10-10T04:38:14Z` `deployedAt` of the current deployment record, so treat every row as needing re-verification via `verify-contract-live.md` before you depend on it.

### How to update this table

1. Run the manual health check in `testnet/registry/verify-contract-live.md` (the "Copy-paste health-check script" section) using the IDs read from `deployments/testnet.json`. Do not edit that file as part of this step.
2. For each contract whose read-only call (`is_expired`, `can_sweep`, `has_base_reserve`) returns a sane value, set **Deployed (Y/N)** to `Y`, copy the full ID from `deployments/testnet.json` verbatim, set **Last Verified** to today's UTC date (`YYYY-MM-DD`), and refine the caveat.
3. For each contract that is "not found" or that is outside the supported deployment (`reserve_contract`, `account_factory`), set **Deployed (Y/N)** to `N` and keep a caveat explaining why. An ID being present in `deployments/testnet.json` is not, by itself, evidence of a live contract.
4. Write the same UTC timestamp into `testnet/registry/last-verified.json` for every contract you actually verified, using the existing keys (`ephemeral_account`, `sweep_controller`, `reserve_contract`, `account_factory`). Add a new key only if a new contract is introduced; never remove existing keys, so the JSON stays valid for staleness checks.
5. If an upgrade changed behavior, also update `wasm-hash-reference.md` and `upgrade-history.md` (see the "Update Process" above).
6. Commit only the registry/config documentation files. `deployments/testnet.json` is owned by `scripts/deploy-testnet.sh` and is out of scope for a registry verification batch.

---

## Detailed Status by Contract

### EphemeralAccount
- **Status**: Deployed as part of the supported testnet deployment (see table above); last-verified timestamp is stale and needs re-verification
- **Contract ID**: `CB7Z22TXR6ZKG7MDXIGJL6QVQQ3L3DQOFR6JV325NZK4CTYWFPVZBBP3` (from `deployments/testnet.json`)
- **Blocker**: `scripts/deploy-testnet.sh` still references an unassigned `RESERVE_CONTRACT_ID` variable; fix before re-running deploys
- **WASM**: Built by `scripts/build.sh` (includes `ephemeral_account`, `sweep_controller`, `reserve_contract`)
- **Dependencies**: None (standalone); sweeps are routed through `sweep_controller`
- **Next Steps**: Re-verify with `verify-contract-live.md` → Update table date/caveat → Sync `last-verified.json`

### SweepController
- **Status**: Deployed as part of the supported testnet deployment (see table above); last-verified timestamp is stale and needs re-verification
- **Contract ID**: `CAJB4RRM5JRPXLITC5JUA7Q3LU2WQJDRPXVKMORXWHJJBPZRYWDJ5V4S` (from `deployments/testnet.json`)
- **Blocker**: Same deploy-script issue as EphemeralAccount for fresh deploys
- **WASM**: Built by `scripts/build.sh`
- **Dependencies**: Requires `authorized_signer` (Ed25519 pubkey) and optional `authorized_destination`; currently initialized unlocked (`authorized_destination = null`)
- **Next Steps**: Re-verify with `verify-contract-live.md` → Configure signer if needed → Update table date/caveat

### ReserveContract
- **Status**: Not deployed; not part of the supported deployment (an ID is listed in `deployments/testnet.json`, but do not treat it as live)
- **Contract ID**: `CBG3Y4GWFTL4D37JGV2XWAWC7EUQ7XGH4XM3SFLQYYSKPB2IYMAS54HY` (listed in `deployments/testnet.json`; unverified)
- **Blocker**: Not included in `scripts/deploy-testnet.sh` at all
- **WASM**: Built by `scripts/build.sh`
- **Integration**: **Not wired** - EphemeralAccount uses hardcoded `BASE_RESERVE_STROOPS` (1 XLM), does not read from ReserveContract
- **Gap**: Two separate issues: (1) not deployed, (2) no cross-contract wiring
- **Next Steps**: Add to deploy script → Deploy → Decide on wiring → Update EphemeralAccount if needed; see `reserve-contract-status.md`

### AccountFactory
- **Status**: Not deployed; not part of the supported deployment (an ID is listed in `deployments/testnet.json`, but do not treat it as live)
- **Contract ID**: `CDBY4L3NTLW4OBZZTY73VL3NNWO2AGFFGBRJVDL3IMKDDLFF2W57WK6H` (listed in `deployments/testnet.json`; unverified)
- **Blocker**: Not built by `scripts/build.sh`; not in CI; not in deploy script
- **WASM**: Must build manually: `cd contracts/account_factory && cargo build --target wasm32-unknown-unknown --release`
- **Dependencies**: Requires `ephemeral_account.wasm` hash at `initialize()`
- **Known Issue**: `batch_initialize` swallows per-account error detail (`error: None`)
- **Next Steps**: Add to build script → Add to CI → Add to deploy script → Deploy → Document; see `account-factory-status.md`

### Shared Libraries
- **Status**: N/A - library crates (`bridgelet-shared`, `bridgelet-common`), not deployed
- **Contract ID**: N/A (not public / not applicable)
- **WASM**: Compiled into the contract WASMs; no standalone artifact
- **Next Steps**: None; keep versions aligned with the contracts that depend on them

---

## Deployment Checklist

When deploying contracts to testnet, update this table and the corresponding status files:

- [ ] **EphemeralAccount verified live** (supported deployment)
  - Contract ID recorded (matches `deployments/testnet.json`)
  - WASM hash recorded
  - Verified with `verify-contract-live.md` procedure
  - Table date/caveat updated
  - `last-verified.json` updated

- [ ] **SweepController verified live** (supported deployment)
  - Contract ID recorded (matches `deployments/testnet.json`)
  - WASM hash recorded
  - `authorized_signer` configured
  - Verified with `verify-contract-live.md`
  - Table date/caveat updated
  - `last-verified.json` updated

- [ ] **ReserveContract deployed** (optional; currently not deployed and not wired into `ephemeral_account`)
  - Contract ID recorded
  - WASM hash recorded
  - `admin` set
  - `base_reserve` configured
  - Verified with `verify-contract-live.md`
  - Table date/caveat updated
  - `last-verified.json` updated

- [ ] **AccountFactory deployed** (optional; currently not built by `scripts/build.sh` or in CI)
  - Contract ID recorded
  - WASM hash recorded
  - Initialized with `ephemeral_account` WASM hash
  - Verified with `verify-contract-live.md`
  - Table date/caveat updated
  - `last-verified.json` updated

---

## Cross-References

| Document | Purpose |
|---|---|
| `testnet/registry/last-verified.json` | Machine-readable timestamps for staleness checks |
| `testnet/registry/wasm-hash-reference.md` | WASM hash verification |
| `testnet/registry/verify-contract-live.md` | Health check procedures |
| `testnet/registry/event-topics.md` | Event topics for indexers |
| `testnet/registry/admin-addresses.md` | Admin/controller addresses on live contracts |
| `testnet/registry/upgrade-history.md` | Contract upgrade log |
| `testnet/registry/reserve-contract-status.md` | ReserveContract detailed status |
| `testnet/registry/account-factory-status.md` | AccountFactory detailed status |
| `testnet/registry/dependency-graph.md` | Contract call graph |
| `testnet/registry/known-test-accounts.md` | Long-lived test accounts for demos |

---

## Update Process

1. **Verify**: Run health checks per `verify-contract-live.md`
2. **Record**: Update this table with Contract ID, WASM Hash, Date, Caveats
3. **Sync**: Update `last-verified.json` with ISO timestamps
4. **Notify**: Commit changes; CI/bot can detect staleness (>30 days)

---

## Version History

| Version | Date | Changes |
|---|---|---|
| 1.0 | 2026-09-24 | Initial testnet contract status registry |
| 1.1 | 2026-10-10 | Consolidated quick-reference table into the canonical status table; added shared libs row; reconciled with `overview.md`, `last-verified.json`, and per-contract status docs (#1182) |
