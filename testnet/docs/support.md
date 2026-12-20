# Testnet Support

Use this page if you are integrating against the **Bridgelet testnet
deployment** and something doesn't behave as expected. For example, an
ephemeral account won't sweep, a contract ID no longer resolves, or a call
that used to work now fails.

## Is it a testnet problem?

Before you file, rule out the common causes:

1. **Check your network settings.** Compare your passphrase, RPC URL and
   contract IDs against [network-config.md](network-config.md). A wrong
   passphrase is the most common cause of `Unauthorized` errors.
2. **Check [changelog.md](changelog.md).** The contracts may have been
   redeployed with new IDs or new behavior since you last integrated.
3. **Check whether testnet was reset.** The SDF resets testnet
   periodically, and a reset wipes every account and contract. If none of
   the IDs in `network-config.md` resolve, that is almost certainly why.
4. **Look up the error code.** The troubleshooting table in
   [getting-started.md](getting-started.md#troubleshooting) covers the
   common failures of `initialize` and `record_payment`.

## Where to report

**For testnet runtime issues** (ephemeral account won't sweep, contract call fails, etc.):

Open an issue on **https://github.com/bridgelet-org/bridgelet-core/issues** with:
- Title: **`[testnet]`** prefix, e.g. `[testnet] ephemeral account won't sweep`
- Label: **`testnet`** (or just use the `[testnet]` prefix if you can't set labels)
- Use the template below under "[What to include](#what-to-include)"

**For other issues**, keep them separate:

| Your problem | Where it goes |
|---|---|
| Deployed testnet contracts, IDs, config, or behavior don't match the docs | `[testnet]` issue + `testnet` label |
| Bug in contract source, tests, build scripts, or feature request | Regular issue (no `testnet` label) |
| Possible security vulnerability, any network | **Report privately** (see [Security issues](#security-issues) below) |

## What to include

Copy this into the issue body:

```markdown
**What I tried:** (function name, e.g. SweepController::execute_sweep)
**What I expected:**
**What happened:** (full error, e.g. `Error(Contract, #2003)`)

- Contract ID(s) called:
- Transaction hash (if submitted):
- Ephemeral account contract ID (if relevant):
- Approximate ledger / UTC time:
- Client: stellar-cli vX.Y / @stellar/stellar-sdk vX.Y / other
- Network passphrase used:
```

A transaction hash is the most useful single detail. You can look it up on
https://stellar.expert/explorer/testnet, and it lets a maintainer reproduce
the exact call.

**Never post secret keys (`S...`) or signing-key material**, even for
throwaway testnet accounts.

## Security issues

If you think you've found a vulnerability, such as a sweep going to an
unauthorized destination or a bypass of signature verification, report it
privately. Use GitHub's **Report a vulnerability** button on the repository's
Security tab. Do this even if you only reproduced it on testnet, because the
same code is intended for mainnet.

## Response expectations

Testnet support is best-effort and handled by the maintainers. No response
time is guaranteed. Issues that block several integrators, such as a testnet
reset that leaves the deployment empty, take priority.
