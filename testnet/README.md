# Bridgelet Testnet (Entry Point)

This directory is the non-deployment reference for using Bridgelet's existing Stellar testnet deployment.

## Scope
- Use this for integration/testing against already-deployed contracts.
- Deployment scripts/workflows remain the source for how deployment is performed (not duplicated here).

## Live Deployment Reference
- Contract IDs / deployment artifacts: see `../deployments/testnet.json` (current deployed IDs).
- Network: Stellar Testnet (passphrase `Test SDF Network ; September 2015`).

## Contract Testnet Status (current)
| Contract | Testnet status | Notes |
|---|---|---|
| `ephemeral_account` | Deployed | Available for testnet integration (see deployment JSON for ID). |
| `sweep_controller` | Deployed | Available for testnet integration (see deployment JSON for ID). |
| `reserve_contract` | Not deployed | Not deployed by current testnet deploy flow. |
| `account_factory` | Not deployed | Not deployed by current testnet deploy flow. |

> Status summary is based on the repository's current deployment/MVV notes; confirm exact IDs in `deployments/testnet.json`.

## Quick Start (integrators)
1. Read `../deployments/testnet.json` for live contract IDs.
2. Use Stellar testnet endpoints/passphrase configured by the project deployment scripts.
3. Verify contract availability on testnet explorer/RPC before debugging app-side issues.

## Related Docs (to be added/expanded)
- Network config details, known testnet limitations, reset/policy/security/registry docs are tracked in `testnet/` issues.
