# Testnet Environment Pre-Flight Checklist

Walk through this before running integration tests against Bridgelet's Stellar
testnet deployment. Every check is read-only and takes a few seconds. The point
is to rule out environment problems — an unfunded account, a typo in the
passphrase, a stale contract ID, an RPC that is down — before you start
debugging what looks like a contract bug.

Run it when:

- setting up a new machine or a CI job;
- starting a test run after a testnet reset or a redeploy;
- a test fails with `Account not found`, `Contract not found`, `bad auth`,
  a timeout, or an unexpected decode error.

For the full setup walkthrough, see
[`soroban-cli-identity-setup.md`](soroban-cli-identity-setup.md). The network
values used below are also in [`network.toml`](network.toml); load that file in
code instead of copying values into fixtures.

---

## The checklist

Copy this into your issue or CI log and tick each box:

```text
[ ] 1. stellar-cli 23.x installed                 (stellar --version)
[ ] 2. Identity exists and is funded              (Horizon /accounts/<G...> returns 200)
[ ] 3. Network passphrase is exactly correct      (getNetwork)
[ ] 4. Soroban RPC is reachable and up to date    (getHealth + getLatestLedger)
[ ] 5. Horizon is reachable                       (Horizon root returns 200)
[ ] 6. Contract IDs are current and live          (staleness-check.md)
[ ] 7. No secret key in testnet/config/ or fixtures
```

Steps 2–4 and 6 are the ones that most often masquerade as contract bugs. Do
not skip them because "the last run worked".

---

## 1. Tooling

The repo pins stellar-cli `23.4.1`; other 23.x builds work too. The binary is
`stellar` (`soroban-cli` was renamed).

```bash
stellar --version
stellar network ls          # "testnet" should be listed
```

If `testnet` is missing, register it explicitly as shown in
[`soroban-cli-identity-setup.md`](soroban-cli-identity-setup.md#1-check-the-network-config).

---

## 2. Funded identity

Simulation and test transactions need a source account that actually exists on
the ledger. Check the `G...` address, not just the local key file:

```bash
SRC=bridgelet-dev                       # your existing identity name
ADDR=$(stellar keys address "$SRC")

curl -s "https://horizon-testnet.stellar.org/accounts/$ADDR"
```

**Pass if:** the response is JSON containing a `native` balance. A `404` means
the identity was never funded, or testnet was reset and wiped it. Fund it:

```bash
stellar keys fund "$SRC" --network testnet
```

If Friendbot is rate-limiting you, use [`../faucet/`](../faucet/README.md).
Use a separate identity per role (creator, relayer, recipient) rather than one
shared key; testnet identities are disposable.

---

## 3. Correct network passphrase

The passphrase must match **exactly**, including the spaces around `;`:

```bash
RPC=${STELLAR_SOROBAN_RPC_URL:-https://soroban-testnet.stellar.org}

curl -s -X POST "$RPC" -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"getNetwork"}'
```

**Pass if:** `"passphrase":"Test SDF Network ; September 2015"`.

A different passphrase means a different network. Signatures and contract
invocations built for it will fail on testnet, often with misleading `bad auth`
errors. See
[`../runbooks/wrong-network-passphrase.md`](../runbooks/wrong-network-passphrase.md).

---

## 4. RPC endpoint reachable and in sync

```bash
curl -s -X POST "$RPC" -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"getHealth"}'

curl -s -X POST "$RPC" -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger"}'
```

**Pass if:** `getHealth` reports `healthy`, and the latest ledger sequence is
advancing when you call `getLatestLedger` twice a few seconds apart. If the
primary RPC is down or lagging, verify a fallback before switching to it:
[`rpc-fallback.md`](rpc-fallback.md). Never auto-retry a **write** across
endpoints; see the warning there.

A sequence *lower* than the one you cached last time is a testnet reset, not a
slow RPC. Treat every cached ID and account as stale.

---

## 5. Horizon reachable

Soroban RPC and Horizon are different services; one being up says nothing about
the other. Multi-asset and sweep payout checks read balances from Horizon.

```bash
curl -s -o /dev/null -w '%{http_code}\n' https://horizon-testnet.stellar.org/
```

**Pass if:** `200`. For an RPC outage on the Horizon side, see
[`../runbooks/rpc-outage.md`](../runbooks/rpc-outage.md).

---

## 6. Contract IDs current and live

Get the IDs from the deployment outputs, not from a chat message or an old
fixture:

- [`deployment-artifacts/contract-ids.txt`](../../deployment-artifacts/contract-ids.txt)
  — flat `KEY=VALUE` list;
- [`deployments/testnet.json`](../../deployments/testnet.json) — structured
  deployment record.

Then run the full read-only check in
[`staleness-check.md`](staleness-check.md). At minimum, simulate one cheap read
on each contract with an existing funded source:

```bash
. deployment-artifacts/contract-ids.txt

stellar contract invoke --id "$EPHEMERAL_ACCOUNT_CONTRACT_ID" --network testnet --source "$SRC" --send no -- get_status
stellar contract invoke --id "$SWEEP_CONTROLLER_CONTRACT_ID"  --network testnet --source "$SRC" --send no -- get_nonce
stellar contract invoke --id "$RESERVE_CONTRACT_CONTRACT_ID"  --network testnet --source "$SRC" --send no -- has_base_reserve
stellar contract invoke --id "$ACCOUNT_FACTORY_CONTRACT_ID"   --network testnet --source "$SRC" --send no -- batch_initialize_count --requests '[]'
```

**Pass if:** every call returns a value. `--send no` means nothing is signed or
submitted. An error, or IDs that differ from the published file, means you are
pointing at a missing or superseded deployment.

After an SDF testnet reset, re-fund your identities and recreate any ephemeral
accounts and token fixtures; see
[`../reset/post-reset-checklist.md`](../reset/post-reset-checklist.md).

---

## 7. No secrets in config

```bash
git grep -nE 'S[A-Z2-7]{55}$' -- testnet/config/ || echo "ok: no secret keys"
```

Nothing under `testnet/config/` should hold a secret key (`S...`), seed phrase,
or signing material. The repo-root `.env` is the only deployment-side secret
flow; see [`README.md`](README.md).

---

## CI-friendly one-shot check

A minimal fail-fast gate for a job that already has `STELLAR_ACCOUNT` set to a
funded identity name and a checkout of this repository:

```bash
#!/usr/bin/env bash
set -euo pipefail

PASSPHRASE="Test SDF Network ; September 2015"
RPC=${STELLAR_SOROBAN_RPC_URL:-https://soroban-testnet.stellar.org}
HORIZON=${STELLAR_HORIZON_URL:-https://horizon-testnet.stellar.org}
SRC=${STELLAR_ACCOUNT:?set STELLAR_ACCOUNT to a funded testnet identity name}

rpc() { curl -s -m 20 -X POST "$RPC" -H 'Content-Type: application/json' \
  -d "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"$1\"}"; }

ADDR=$(stellar keys address "$SRC")
rpc getNetwork | grep -qF "$PASSPHRASE"          || { echo "FAIL: passphrase"; exit 1; }
rpc getHealth  | grep -q healthy                 || { echo "FAIL: RPC health"; exit 1; }
curl -sf "$HORIZON/accounts/$ADDR" | grep -q native \
                                               || { echo "FAIL: identity not funded"; exit 1; }

set -a; source deployment-artifacts/contract-ids.txt; set +a
stellar contract invoke --id "$EPHEMERAL_ACCOUNT_CONTRACT_ID" --network testnet --source "$SRC" --send no -- get_status >/dev/null \
  || { echo "FAIL: EphemeralAccount did not respond"; exit 1; }
stellar contract invoke --id "$SWEEP_CONTROLLER_CONTRACT_ID" --network testnet --source "$SRC" --send no -- get_nonce >/dev/null \
  || { echo "FAIL: SweepController did not respond"; exit 1; }

echo "PASS: testnet environment ready"
```

This is a gate, not a diagnosis. When it fails, follow the linked runbooks
above rather than relaxing the check.

---

## If a check fails

| Symptom | First place to look |
|---|---|
| Identity `404` / `Account not found` | Step 2, [`../faucet/troubleshooting.md`](../faucet/troubleshooting.md) |
| `bad auth`, signature rejected | Step 3, wrong-passphrase runbook |
| RPC timeouts / 5xx | Step 4, [`rpc-fallback.md`](rpc-fallback.md), [`../runbooks/rpc-outage.md`](../runbooks/rpc-outage.md) |
| Horizon errors | Step 5 |
| `Contract not found`, decode errors | Step 6, [`staleness-check.md`](staleness-check.md) |
| Everything failed at once | SDF testnet reset; [`../reset/post-reset-checklist.md`](../reset/post-reset-checklist.md) |

---

## Related

- [`soroban-cli-identity-setup.md`](soroban-cli-identity-setup.md): identity and network setup
- [`network.toml`](network.toml): machine-readable network values
- [`staleness-check.md`](staleness-check.md): full contract-ID staleness check
- [`rpc-fallback.md`](rpc-fallback.md): alternative RPC endpoints
- [`multi-asset-testing.md`](multi-asset-testing.md), [`reserve-values.md`](reserve-values.md): test-specific follow-ups
- [`../docs/troubleshooting-index.md`](../docs/troubleshooting-index.md): symptom index
- [`CHANGELOG-config.md`](CHANGELOG-config.md): changes to files in this directory
