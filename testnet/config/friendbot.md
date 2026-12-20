# Friendbot Funding for Bridgelet Test Accounts

[Friendbot](https://friendbot.stellar.org) is the public Stellar testnet faucet
operated by the Stellar Development Foundation (SDF), **not** by Bridgelet. It
creates and funds a `G...` account with test XLM so the account can pay
transaction fees. This page explains how Friendbot fits the Bridgelet testnet
flows: funding a `CREATOR_ADDRESS`-equivalent identity, a recipient or sweep
destination, a relayer, and reusable test accounts.

> The canonical funding hub is [`../faucet/README.md`](../faucet/README.md). Use
> it together with this page. Friendbot availability, limits and response time
> are outside Bridgelet's control; testnet support here is best effort.

Network values are kept in [`network.toml`](network.toml). Load that file
instead of copying endpoints out of prose.

| Setting | Value |
|---|---|
| Friendbot URL | `https://friendbot.stellar.org` |
| Request form | `https://friendbot.stellar.org/?addr=<G...>` |
| Horizon URL (to verify funding) | `https://horizon-testnet.stellar.org` |
| Network passphrase | `Test SDF Network ; September 2015` |

---

## What Friendbot does and does not do

| Friendbot does | Friendbot does not |
|---|---|
| Fund a public `G...` account with test XLM on Stellar testnet | Fund a `C...` contract ID or any contract address |
| Create the account on-ledger so it can pay fees | Deploy or `initialize` a Bridgelet contract |
| Answer one request for one `G...` address | Call `record_payment()` or move SEP-41 token balances |
| Return a response | Guarantee a fixed payout, a response time, or uptime |

`record_payment()` is bookkeeping only. A sweep needs a real token balance,
which is separate from funding the fee payer. See
[`multi-asset-testing.md`](multi-asset-testing.md) for SEP-41 test tokens and
[`../examples/create-and-fund-ephemeral-account.md`](../examples/create-and-fund-ephemeral-account.md)
for the create-then-pay flow.

Never send a funding request to a `C...` contract ID. Friendbot takes a public
`G...` account address only.

---

## Which Bridgelet test identities need funding

Each role in a Bridgelet flow should use its own testnet identity. See
[`soroban-cli-identity-setup.md`](soroban-cli-identity-setup.md) for
`stellar keys generate`, `stellar keys fund` and `stellar network add`.

| Bridgelet role | Example identity | Why it needs test XLM | Fund with Friendbot? |
|---|---|---|---|
| Deployer / creator (`CREATOR_ADDRESS` equivalent) | `bridgelet-deployer` | Pays fees for `scripts/deploy-testnet.sh`, `initialize()` and other state-changing calls | Yes, before any call |
| Relayer (gas-free `claim()` path) | `bridgelet-relayer` | Submits the claim transaction and pays its fees | Yes, before submitting |
| Recipient / sweep destination | `bridgelet-recipient` | Must exist on-ledger to sign a claim auth entry or receive a payout; pays fees when it submits its own transactions | Yes, before using it as a destination |
| Recovery address (`RECOVERY_ADDRESS` equivalent) | `bridgelet-recovery` | Used as `recovery_address` at `initialize()`; needs test XLM only if it will submit transactions itself | Fund if it signs; otherwise verify the address is a valid `G...` |
| Reusable test pool | `bridgelet-pool-1` ... `bridgelet-pool-5` | Fee payers and holders across one suite run | Yes, once per run, then reuse |
| Deployed contract instance (`EphemeralAccount`, `SweepController`) | `C...` | Contracts do not pay fees or hold classic XLM balances for fees | No, Friendbot cannot fund a contract ID |

Notes per role:

- **Deployer / creator.** The root `.env.example` expects `SIGNER_SECRET_KEY`
  (the funding account) and `CREATOR_ADDRESS` (the address that initializes
  `SweepController`). For a local test, generate one identity and use its public
  key as `CREATOR_ADDRESS`. Fund it before you run the deploy script or any
  `stellar contract invoke`.
- **Recipient / destination.** For a signed `execute_sweep()`, the destination
  must match the controller's authorized destination when the controller is in
  locked mode. For the gas-free `claim()` path, the recipient signs a Soroban
  auth entry. Fund the identity first so it exists on-ledger and can pay fees
  when needed. Verify the public key you funded is exactly the one you pass as
  `--destination` or `--recipient`.
- **Recovery address.** `initialize()` accepts a `G...` address; it does not
  require that address to be funded. Fund it only if that identity will submit
  its own transactions. The address is fixed at `initialize()`.
- **Contract instances.** Deploying or initializing an `EphemeralAccount` needs
  a funded fee-paying identity, not a funded contract. A `C...` contract ID is
  not a faucet target.

---

## Funding a test identity

### With stellar-cli

```bash
# Generate and fund in one step
stellar keys generate bridgelet-creator --network testnet --fund

# Or fund an existing identity
stellar keys fund bridgelet-creator --network testnet
```

`stellar keys fund` is a client of the same public Friendbot service, not a
separate faucet. It works on networks that provide Friendbot (testnet and
futurenet) and fails on mainnet.

### Directly with curl

Read the public key first, then pass only that public `G...` address:

```bash
stellar keys address bridgelet-creator
export CREATOR_ADDRESS=<PUBLIC_G_ADDRESS>

curl --fail-with-body --silent --show-error \
  "https://friendbot.stellar.org/?addr=$CREATOR_ADDRESS"
```

Never put a secret key (`S...`) or seed phrase in the URL, a log, a chat
message or version control. Only public `G...` addresses go in a funding
request.

### Verify the account on Horizon

A faucet response is not proof that the balance changed. Check the account on
Horizon before you continue:

```bash
curl --fail-with-body --silent --show-error \
  "https://horizon-testnet.stellar.org/accounts/$CREATOR_ADDRESS"
```

A funded account returns JSON with a `balances` array that includes a `native`
entry. An unfunded account returns HTTP 404. Compare balances in integer
stroops (1 XLM = 10,000,000 stroops), not as floating-point XLM.

---

## Funding patterns for integration suites

A live testnet suite should not fund a fresh account for every test. Friendbot
is a shared, rate-limited service; fund a small pool once and reuse it.

1. Fund a pool of 3–5 `G...` accounts at the start of a suite run.
2. Reuse those funded Stellar accounts across tests.
3. Deploy a fresh `EphemeralAccount` contract instance for each test that needs
   a sweepable account. The contract instance is single-use; the funded Stellar
   account is reusable.

The same rule applies to sweep tests: fund the creator, recipient/destination
and relayer identities once, then reuse them for each new `EphemeralAccount`
instance. See
[`../examples/integration-test-harness-notes.md`](../examples/integration-test-harness-notes.md)
for the pool pattern and latency model, and
[`../faucet/bulk-funding-notes.md`](../faucet/bulk-funding-notes.md) for the
serial funding loop.

---

## Limits, retries and alternatives

No project-specific measured Friendbot rate limits are recorded in this
repository. Do not hard-code a wait or a call count as a synchronization
primitive. Treat throttling as a signal to slow down:

- Verify the account on Horizon before each retry.
- Retry with bounded exponential backoff and jitter.
- Fund accounts one at a time, not in parallel.
- Do not use proxies or VPNs to evade throttling.

For failures and workarounds, see:

- [`../faucet/troubleshooting.md`](../faucet/troubleshooting.md) — failed, timed
  out or throttled requests
- [`../faucet/rate-limit-workaround-etiquette.md`](../faucet/rate-limit-workaround-etiquette.md)
  — accepted intermediary-funding pattern
- [`../faucet/alternative-funding.md`](../faucet/alternative-funding.md) —
  funding paths when Friendbot is down
- [`../faucet/funding-audit-log.md`](../faucet/funding-audit-log.md) — recording
  funding of long-lived demo or intermediary accounts

If Horizon or Soroban RPC is also failing, or the latest ledger went backwards,
follow [`../runbooks/rpc-outage.md`](../runbooks/rpc-outage.md) instead of
re-funding blindly. If testnet was reset, follow
[`../reset/post-reset-checklist.md`](../reset/post-reset-checklist.md) and fund
each identity again.

---

## Security notes

- Never commit a secret key (`S...`), seed phrase or local identity file. Keep
  secrets out of `testnet/config/`; see [`README.md`](README.md).
- Treat testnet identities as disposable. Never reuse a testnet secret key on
  mainnet.
- Only public `G...` addresses belong in a faucet request or an issue.
- Do not send funds to a `C...` contract ID or an address you copied from an
  unverified document.

---

## Related documents

- [`../faucet/README.md`](../faucet/README.md) — canonical funding hub
- [`soroban-cli-identity-setup.md`](soroban-cli-identity-setup.md) — testnet
  identities and network setup
- [`network.toml`](network.toml) — machine-readable testnet network values
- [`../docs/network-config.md`](../docs/network-config.md) — endpoints and
  passphrase in prose
- [`../docs/overview.md`](../docs/overview.md) — which contracts are deployed
  to testnet
- [`../monitoring/balance-thresholds.md`](../monitoring/balance-thresholds.md) —
  when to re-fund an identity
- [`../examples/integration-test-harness-notes.md`](../examples/integration-test-harness-notes.md)
  — test account pooling and latency
- [`multi-asset-testing.md`](multi-asset-testing.md) — SEP-41 test tokens
