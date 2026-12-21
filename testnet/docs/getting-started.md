# Five-minute Testnet quickstart

Use the Stellar CLI to create and initialize a fresh `EphemeralAccount`, then
record a sample XLM payment on Stellar Testnet.

## Before you start

- Install `stellar` CLI 23.4.1, plus `curl` and `jq`.
- Testnet is built into the CLI as `--network testnet`. Its Soroban RPC is
  `https://soroban-testnet.stellar.org` and its passphrase is
  `Test SDF Network ; September 2015`. See [network-config.md](network-config.md).
- The latest checked-in deployment record lists the shared `EphemeralAccount`
  ID as
  `CB7Z22TXR6ZKG7MDXIGJL6QVQQ3L3DQOFR6JV325NZK4CTYWFPVZBBP3` and its installed
  WASM hash as
  `5e667ea0687341bdccc81538492143b573777dd04b2450cdeb89b02cee62c58e`; the
  `SweepController` ID is
  `CAJB4RRM5JRPXLITC5JUA7Q3LU2WQJDRPXVKMORXWHJJBPZRYWDJ5V4S`. Native XLM's
  Stellar Asset Contract ID is
  `CDLZFC3SYJYDZT7K67VZ75HPJVIEUVNIXF47ZG2FB2RMQQVU2HHGCYSC`. Testnet can
  reset, so these recorded values are not proof that a contract is still live.
  The shared instance is already initialized; do **not** call `initialize` on
  it. This walkthrough creates a fresh instance from its WASM.

## 1. Create and fund a test identity

```bash
stellar keys generate alice --network testnet --fund
ME=$(stellar keys address alice)
```

`alice` is used as the transaction signer, creator, recovery address,
controller, and admin for this smoke test. Use separate identities and a
SweepController as the authorized controller in a real integration.

## 2. Deploy a fresh `EphemeralAccount`

Read the installed WASM hash from the deployment record, then deploy a new
instance that can be initialized:

```bash
EPHEMERAL_WASM_HASH=$(jq -er '.config.ephemeralAccountWasmHash' deployments/testnet.json)
EA_ID=$(stellar contract deploy \
  --wasm-hash "$EPHEMERAL_WASM_HASH" \
  --source alice \
  --network testnet)
echo "EphemeralAccount: $EA_ID"
```

## 3. Initialize it

`expiry_ledger` must be greater than the current ledger. Adding 10,000 ledgers
gives roughly 14 hours:

```bash
LATEST=$(curl -fsS https://soroban-testnet.stellar.org \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger"}' \
  | jq -er '.result.sequence')

stellar contract invoke --id "$EA_ID" --source alice --network testnet \
  -- initialize \
  --creator "$ME" \
  --expiry_ledger "$((LATEST + 10000))" \
  --recovery_address "$ME" \
  --authorized_controller "$ME" \
  --admin "$ME"
```

## 4. Record a sample XLM payment

Amounts are in stroops (1 XLM = 10,000,000 stroops). `record_payment` records
payment metadata; it does **not** transfer XLM or verify that a payment was
made. Each instance accepts one recorded payment per asset.

```bash
XLM_ASSET_ID=$(stellar contract id asset --asset native --network testnet)

stellar contract invoke --id "$EA_ID" --source alice --network testnet \
  -- record_payment \
  --amount 1000000000 \
  --asset "$XLM_ASSET_ID"
```

## 5. Confirm the result

```bash
stellar contract invoke --id "$EA_ID" --source alice --network testnet \
  --send no -- get_info
```

The result should show `status: 1` (`PaymentReceived`), `payment_count: 1`,
and the recorded amount and XLM asset. The `--send no` read simulates without
submitting a transaction.

For the full interface, see the [API reference](../../docs/api-reference.md)
and [Soroban CLI quick reference](soroban-cli-quickref.md). For current
deployment IDs and reset caveats, see [network-config.md](network-config.md)
and [the live-contract verification procedure](../registry/verify-contract-live.md).
