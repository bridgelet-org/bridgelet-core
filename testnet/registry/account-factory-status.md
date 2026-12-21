# AccountFactory Testnet Status

## Overview

Since `account_factory` is "real but entirely undocumented and undeployed" per the main README, this document tracks exactly what would need to happen (built by `scripts/build.sh`, deployed, tested in CI) before it could appear in `testnet/registry/contract-status.md` as deployed — without this batch actually performing any of those excluded-folder changes itself.

## Current Status

| Aspect | Status | Details |
|---|---|---|
| **Built by Build Script** | ✅ Yes | `scripts/build.sh` runs `stellar contract build` at the workspace root, which builds all four crates including `account_factory` |
| **Tested in CI** | ✅ Yes | `.github/workflows/test.yml` runs `cargo test`, `cargo fmt --check`, and `cargo clippy` for `account_factory` |
| **Deployed by Deploy Script** | ✅ Yes | `scripts/deploy-testnet.sh` and `.github/workflows/deploy-testnet.yml` deploy and initialize `account_factory` with the `ephemeral_account` WASM hash |
| **Verified Live on Testnet** | ❌ No | `testnet/registry/contract-status.md` still lists `account_factory` as not deployed; no verified on-chain presence |
| **Recorded Contract ID** | ⚠️ Unverified | `deployments/testnet.json` contains `CDBY4L3NTLW4OBZZTY73VL3NNWO2AGFFGBRJVDL3IMKDDLFF2W57WK6H`, but this ID has not been verified on-chain |
| **WASM Hash** | Not recorded | No entry in `testnet/registry/wasm-hash-reference.md` |
| **Documentation** | ❌ None | Not in README, api-reference.md, or architecture.md |

> **Note:** `account_factory` has **no verified live testnet presence**. The contract ID
> `CDBY4L3NTLW4OBZZTY73VL3NNWO2AGFFGBRJVDL3IMKDDLFF2W57WK6H` in `deployments/testnet.json` is
> unverified on-chain, and `testnet/registry/contract-status.md` still lists `account_factory`
> as not deployed.

## Required Steps Before Listing as Deployed

This is a tracking checklist only. **This documentation batch performs none of the
build, CI, deploy, or registry changes listed below** — those live in excluded folders
(`scripts/`, `.github/`, `deployments/`, `testnet/registry/contract-status.md`,
`testnet/registry/wasm-hash-reference.md`).

- [ ] **Confirm build output**: run `scripts/build.sh` and confirm the workspace build
      produces `account_factory.wasm` alongside the other three contracts.
- [ ] **Confirm deploy script**: verify `scripts/deploy-testnet.sh` deploys
      `account_factory` and initializes it with the `ephemeral_account` WASM hash.
- [ ] **Confirm deploy workflow**: verify `.github/workflows/deploy-testnet.yml` deploys
      and initializes `account_factory` with the `ephemeral_account` WASM hash.
- [ ] **Confirm CI coverage**: verify `.github/workflows/test.yml` runs `cargo test`,
      `cargo fmt --check`, and `cargo clippy` for `account_factory`.
- [ ] **Deploy and verify on-chain**: deploy `account_factory` to testnet, initialize it
      with the `ephemeral_account` WASM hash, and verify the contract ID is live
      (read-only invoke succeeds; batch operation exercised per
      `testnet/registry/verify-contract-live.md`).
- [ ] **Record ID and WASM hash**: add the verified contract ID and WASM hash to
      `testnet/registry/wasm-hash-reference.md` (and `deployments/testnet.json` if the
      recorded ID changes).
- [ ] **Update contract status**: only after the above are complete, update the
      `AccountFactory` row in `testnet/registry/contract-status.md` from "not deployed"
      to deployed, with the verified ID, WASM hash, and verification date.

## Contract Interface (Current)

```rust
// AccountFactory
fn initialize(env: Env, ephemeral_account_wasm_hash: BytesN<32>);
fn batch_initialize(
    env: Env,
    creator: Address,
    requests: Vec<AccountInitRequest>,
) -> Vec<AccountInitResult>;
fn batch_initialize_paginated(
    env: Env,
    creator: Address,
    requests: Vec<AccountInitRequest>,
    params: PaginationParams,
) -> PaginatedAccountInitResultResponse;
fn batch_initialize_count(env: Env, requests: Vec<AccountInitRequest>) -> u32;
```

### Known Gaps (Not Fixed by This Batch)

1. **Error detail dropped**: `AccountInitResult.error` is always `None` on failure
2. **No event emission**: Factory emits no events for account creation
3. **Salt derivation**: Uses simple index-based salt (0, 1, 2...); not cryptographically random
4. **No access control**: `initialize()` has no auth; anyone can set WASM hash
5. **Fixed controller/admin**: All created accounts get `authorized_controller = creator` and `admin = creator`

## Verification Commands (Post-Deployment)

```bash
# Check factory initialized with correct WASM hash
# (No direct getter; verify by deploying test account)

# Test batch_initialize_count
stellar contract invoke \
  --id $ACCOUNT_FACTORY_ID \
  --network testnet \
  --source testnet-healthcheck \
  -- \
  batch_initialize_count \
  --requests '[{"expiry_ledger": 999999999, "recovery_address": "GXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXXX"}]'

# Test paginated batch_initialize (dry-run with small limit)
stellar contract invoke \
  --id $ACCOUNT_FACTORY_ID \
  --network testnet \
  --source testnet-deployer \
  -- \
  batch_initialize_paginated \
  --creator <TEST_CREATOR> \
  --requests '[...]' \
  --params '{"limit": 1, "cursor_index": 4294967295}'
```

## Testing Requirements

Before considering AccountFactory "testnet-ready":

- [ ] Unit tests pass (`cargo test -p account_factory`)
- [ ] Integration tests added (deploy + batch_initialize + verify accounts)
- [ ] Pagination tested (multi-page batch_initialize_paginated)
- [ ] Error handling verified (duplicate init, invalid expiry, etc.)
- [ ] Gas costs measured for various batch sizes
- [ ] Salt collision resistance verified

## Related Documentation

- `testnet/registry/contract-status.md` - Overall contract status table (still lists `account_factory` as not deployed)
- `testnet/registry/dependency-graph.md` - Contract dependency graph (shows `account_factory` → `ephemeral_account` WASM hash dependency)
- `testnet/registry/wasm-hash-reference.md` - WASM hash tracking (no `account_factory` entry yet)
- `testnet/registry/verify-contract-live.md` - Health check procedures
- `testnet/runbooks/account-factory-batch-failure.md` - Failure investigation runbook
- `docs/api-reference.md` - API reference (needs AccountFactory section)
- `docs/architecture.md` - Architecture doc (has AccountFactory section)

---

## Version History

| Version | Date | Changes |
|---|---|---|
| 1.0 | 2026-09-24 | Initial AccountFactory status tracking |

---

## Definition of done: criteria to appear in contract-status.md

`account_factory` must not be marked as deployed in `testnet/registry/contract-status.md` until every item below is satisfied. This is a tracking checklist only; performing any of these build, CI, deploy, or registry changes is **out of scope for this documentation batch**.

- [ ] **Build output confirmed**: `scripts/build.sh` (workspace-root `stellar contract build`) produces `account_factory.wasm`.
- [ ] **Deploy script confirmed**: `scripts/deploy-testnet.sh` deploys `account_factory` and initializes it with the `ephemeral_account` WASM hash.
- [ ] **Deploy workflow confirmed**: `.github/workflows/deploy-testnet.yml` deploys and initializes `account_factory` with the `ephemeral_account` WASM hash.
- [ ] **CI coverage confirmed**: `.github/workflows/test.yml` runs `cargo test`, `cargo fmt --check`, and `cargo clippy` for `account_factory`.
- [ ] **Deployed and verified on-chain**: a read-only invoke against the factory ID succeeds and a batch operation is exercised per `testnet/registry/verify-contract-live.md`.
- [ ] **ID and WASM hash recorded**: `testnet/registry/wasm-hash-reference.md` (and `deployments/testnet.json`) show the verified contract ID and WASM hash.
- [ ] **Registry updated**: `testnet/registry/contract-status.md` shows the deployed ID, WASM hash, and verification date.

Only after all boxes are checked should the `AccountFactory` row in `contract-status.md` be changed from "not deployed" to deployed.
