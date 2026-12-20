# Testnet Funding Audit Log

Lightweight record for long-lived demo/test accounts so balance drops can be explained.

## Purpose
- Distinguish normal test activity from unexpected draining.
- Record when/how much an account was funded.

## Log Format
| Date (UTC) | Account (public key / label) | Amount | Source (Friendbot / transfer / other) | Tx/Request ref | Funded by | Notes |
|---|---|---:|---|---|---|---|
| YYYY-MM-DD | G... / demo-1 | 10000 XLM | Friendbot | <tx/link> | <name> | initial funding |

## Operating Notes
- Append an entry for every manual top-up of shared demo accounts.
- If a balance drops unexpectedly, check this log before resetting assumptions.
- Before a reset, copy the final relevant rows into reset notes.

## Funding Source / Rate-Limit Workaround Notes (#related)
- Prefer direct Friendbot funding when available.
- If Friendbot is rate-limited, use an already-funded intermediary testnet account to transfer funds (document the intermediary and tx hash in the log). Do not rely on undocumented private workarounds.
- Record whether funding was Friendbot-funded vs transfer-funded so later troubleshooting knows the origin.
