# Testnet Funding Source Notes (Friendbot vs Other)

Record how demo/example accounts were funded to avoid confusion during resets/troubleshooting.

## Why this matters
- Friendbot-funded accounts depend on Friendbot availability and are wiped on testnet resets.
- Transfers from other testnet accounts have different provenance and may indicate shared-drain behavior.

## Account Funding Record
| Account label | Public key | Funding source | Date (UTC) | Evidence (tx/link) | Notes |
|---|---|---|---|---|---|
| demo-account-1 | G... | Friendbot | YYYY-MM-DD | <link> | subject to reset wipe |
| demo-account-2 | G... | transfer from G... | YYYY-MM-DD | <tx> | intermediary used during rate limit |

## Guidance
- When adding a new demo/example account, record its source immediately.
- During incident/debugging, confirm source before assuming faucet outage or drain.

## Cross-Contract Call Samples (to capture)
Capture real testnet traces for reference (one success each):
- `SweepController` -> `EphemeralAccount` `execute_sweep` (success): record tx hash, caller, involved contract IDs, result.
- `SweepController`/flow -> `claim` (success): record tx hash, caller, involved contract IDs, result.

Store links/hashes here once observed so contributors can study concrete traces.
