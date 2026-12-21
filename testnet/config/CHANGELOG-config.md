# Testnet Config Changelog

This log tracks changes to files under **`testnet/config/`**: consumption
templates, machine-readable network values, the schema, and the integrator
guides in this directory. It is deliberately separate from
[`../docs/changelog.md`](../docs/changelog.md), which records changes to the
**deployed testnet contracts** (new IDs, redeploys, resets).

The two change for different reasons. A config edit can affect integrators even
when nothing is redeployed — for example a renamed field in a config template,
a new required environment variable, a changed checklist step, or corrected
guidance about a reserve value. Those are the changes this file is for.

> Entries before this file was created (2026-12-21) were reconstructed from git
> history for `testnet/config/`, so date and file lists come from the commits
> named in each entry.

---

## How to update this file

Add an entry at the **top**, under `Unreleased` until it is merged, then move it
into a dated section. Include:

- **Date** (UTC, `YYYY-MM-DD`) and the files changed.
- **What changed.** Enough detail for an integrator to decide whether to reread
  the file — especially config-shape changes (renamed/removed keys, new
  required fields, changed defaults).
- **Action required.** What integrators must do, or "none".

If a change alters key names or structure in [`network.toml`](network.toml),
bump its `schema_version` and say so here. If a config change accompanies a
contract redeploy or reset, also add the deployment side to
[`../docs/changelog.md`](../docs/changelog.md) and link the two entries.

Entry template:

```markdown
## YYYY-MM-DD — <short title>

Files: <paths under testnet/config/>
What changed: <config-shape or guidance change>
Action required: none | <what integrators must do>
```

---

## Unreleased

### 2026-12-21 — pre-flight checklist and a config-specific changelog

Files: `environment-checklist.md` (new), `CHANGELOG-config.md` (new),
`README.md`, `multi-asset-testing.md`, `reserve-values.md`.

What changed:

- Added a short pre-flight checklist for anyone about to run integration tests
  against testnet: funded identity, exact network passphrase, reachable RPC and
  Horizon, current contract IDs, and no secrets in this directory. Includes a
  CI-friendly fail-fast gate.
- Added this changelog so config-shape changes in this subdirectory are visible
  without reading the deployment changelog.
- Linked both new files from the directory README, and cross-linked them from
  the multi-asset and reserve-value guides.

Action required: none. Both files are opt-in; existing configs and fixtures are
unaffected.

---

## 2026-11-20 — expiry, claim, nonce, wallet and local-vs-testnet guidance

Files: `expiry-ledger-testing.md`, `gas-free-claim-testing.md`,
`nonce-tracking.md`, `local-vs-testnet.md` (new), `wallet-compatibility.md`
(new).

What changed: expanded test guidance for claims, nonce handling and wallets,
and added a page distinguishing local sandbox testing from live testnet.

Action required: none.

---

## 2026-11-19 — contract ID schema

Files: `schema/contract-ids.schema.json` (new).

What changed: added a JSON Schema for contract-ID files, giving integrators a
way to validate the shape of `deployment-artifacts/contract-ids.txt`-style
consumption config.

Action required: none, unless you validate your own ID files against the
schema.

---

## 2026-11-19 — multi-asset and reserve-value guides

Files: `multi-asset-testing.md`, `reserve-values.md` (both new).

What changed: documented commonly used testnet tokens (including how to issue
your own SEP-41/SAC assets) for multi-asset sweep testing, and documented that
reserve reclaim on testnet uses EphemeralAccount's compiled-in
`BASE_RESERVE_STROOPS`, not the admin-settable value in ReserveContract.

Action required: none. These are explanatory docs; no config shape changed.

---

## 2026-11-19 — RPC fallback and staleness checks

Files: `rpc-fallback.md`, `staleness-check.md` (both new).

What changed: listed alternative public Soroban RPC endpoints with a
verification procedure, and added a read-only check for cached contract IDs
after redeploys and testnet resets.

Action required: none, but integrators caching IDs should adopt the staleness
check.

---

## 2026-11-19 — machine-readable network config

Files: `network.toml` (new), `README.md`, `soroban-cli-identity-setup.md`.

What changed: added `network.toml` with `schema_version = 1` as the
machine-readable source of passphrase and endpoint values, documented how to
load it (Python, TypeScript, Rust, shell), and clarified the identity/network
setup steps. Contract IDs are intentionally not duplicated in this file; they
are sourced from the deploy outputs.

Action required: none. New consumers should load `network.toml` rather than
copying values from prose docs. Keep it in sync with `.env.example` and
`../docs/network-config.md`.

---

## 2026-09-24 — config guides and refund/cancellation notes

Files: `expiry-ledger-testing.md`, `gas-free-claim-testing.md`,
`nonce-tracking.md`, `soroban-cli-identity-setup.md`, `Refund-cancellation.md`
(all new).

What changed: first set of integrator-facing test guides covering expiry
ledgers, gas-free claims, nonce tracking, CLI identity setup, and
refund/cancellation behavior.

Action required: none.

---

## 2026-09-23 — directory README

Files: `README.md` (new).

What changed: defined `testnet/config/` as integrator-facing consumption config
(read-only, no secrets), distinguished it from the repo-root `.env.example`
deployment flow, and recorded where contract IDs come from.

Action required: none.

---

## Related

- [`../docs/changelog.md`](../docs/changelog.md): changes to the deployed testnet contracts
- [`README.md`](README.md): what this directory is and where its values come from
- [`network.toml`](network.toml): versioned machine-readable network values
