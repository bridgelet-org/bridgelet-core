# Reproducing the deployed EphemeralAccount wasm

- Contract: `CB7Z22TXR6ZKG7MDXIGJL6QVQQ3L3DQOFR6JV325NZK4CTYWFPVZBBP3` (Stellar testnet)
- Wasm sha256: `5e667ea0687341bdccc81538492143b573777dd04b2450cdeb89b02cee62c58e`
- Source commit: `bbe4d874df5757a87e37bb4454b1b9b72a95f510`
- Toolchain used: stellar-cli 23.4.1, `stellar contract build` (target `wasm32v1-none`), Rust 1.92.0

Newer commits on `main` produce a different wasm. The deployed contract matches this older commit only.

## Steps
```sh
git clone https://github.com/bridgelet-org/bridgelet-core && cd bridgelet-core
git checkout bbe4d874df5757a87e37bb4454b1b9b72a95f510
stellar contract build
sha256sum target/wasm32v1-none/release/ephemeral_account.wasm

stellar contract fetch --id CB7Z22TXR6ZKG7MDXIGJL6QVQQ3L3DQOFR6JV325NZK4CTYWFPVZBBP3 \
  --rpc-url https://soroban-testnet.stellar.org \
  --network-passphrase "Test SDF Network ; September 2015" --out-file deployed.wasm
sha256sum deployed.wasm
```
Both hashes must equal the value above. Other toolchain versions may produce different bytes.

## Registry
Published to Stellar Registry (unverified channel): `unverified/bridgelet-ephemeral-account` v0.1.0.
Publish tx: https://stellar.expert/explorer/testnet/tx/e807dcc5a8026f08fe6d4c227cefdcdbb690faa574ad49185d65dd4985395fd7
Not a "verified" registry entry and not a CI-attested build.