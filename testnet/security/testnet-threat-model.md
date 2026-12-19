# Testnet Threat Model (Lightweight)

Testnet holds no real funds, but it is still used for demos/integration. This model focuses on realistic testnet risks.

## In Scope (real risks)
- **Integration credibility:** broken/misconfigured testnet deployments cause false negatives and wasted debugging.
- **Griefing / disruption:** shared demo accounts or endpoints can be drained/spammed, disrupting testing.
- **Reputational/demo risk:** failures or embarrassing behavior during public demos.
- **Key confusion:** accidental reuse/mishandling of keys intended for other environments.

## Out of Scope / Lower Concern
- Direct monetary loss from on-chain testnet assets (no real value).
- Mainnet-grade economic attack impact (unless it reveals a real code flaw).

## Mitigations (minimal)
- Use dedicated testnet-only keys and never reuse mainnet-intended keys.
- Keep shared demo account usage documented and auditable.
- Record deployment IDs and reset events so integrators can tell stale state from bugs.
- Treat public demos as production-like for availability/observability, not for asset value.

## Deprecation Policy (superseded testnet contract IDs)
- Mark superseded IDs as "previously live" in registry/history docs immediately after reset/redeploy.
- Keep superseded IDs documented for a reasonable troubleshooting window (default: 30 days or one subsequent reset, whichever is later).
- After that window, remove them from active docs but keep them in historical deployment records if needed for audit/debug history.
- Never silently replace an ID without noting the replacement and date.
