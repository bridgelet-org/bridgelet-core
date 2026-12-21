# Testnet vs Mainnet Key Reuse Warning

## Warning (read first)
**Do not reuse any mainnet-intended keypair for testnet experimentation.**

A key exposed during testnet development (logs, screenshots, CI, shared scripts, demos) is unsafe to reuse on mainnet. Even though testnet value is not real, key compromise is real.

## Safe Practice
- Generate dedicated testnet-only keypairs.
- Label keys clearly (`testnet-only`, never mainnet).
- Never paste secret keys into issues, PRs, chat logs, or screenshots.
- If a key may be promoted to mainnet use later, treat it as already compromised for mainnet and replace it.

## If Reuse Happened
- Stop using the key immediately for any future mainnet plan.
- Rotate to a new keypair; update docs/scripts that reference the old public key.
- Record the incident in testnet notes (no secrets).

## Third-Party Dependency Status (testnet ops reference)
When testnet behavior looks broken, confirm upstream dependencies before debugging Bridgelet contracts:
- Friendbot: https://friendbot.stellar.org/ (funding availability/rate limits)
- Horizon testnet: https://horizon-testnet.stellar.org/ (network/API health)
- Soroban RPC testnet: https://soroban-testnet.stellar.org/ (RPC health)
- Stellar Expert: https://stellar.expert/explorer/testnet (explorer/indexing)

Check these first to distinguish "us" vs "upstream" during triage.
