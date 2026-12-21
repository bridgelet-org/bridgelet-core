# Testnet Rate Limits

This document summarizes the rate limiting behavior integrators should expect when calling the public Stellar testnet endpoints, and points to the authoritative sources for the exact numbers.

> **Important:** Rate limits on the public testnet are set and operated by the Stellar Development Foundation (SDF). They are **not contractual**, may be adjusted at any time, and can change **without notice** — including during periods of high load or abuse. Treat the figures below as a rough orientation only, and always design your integration to handle throttling gracefully.

## Public endpoints covered

| Service | Base URL | Notes |
| --- | --- | --- |
| Horizon (testnet) | `https://horizon-testnet.stellar.org` | REST API for accounts, transactions, ledgers, offers, etc. |
| Soroban RPC (testnet) | `https://soroban-testnet.stellar.org` | JSON-RPC for simulation, submission, events, and ledger queries. |

See [network-config.md](./network-config.md) for the full list of testnet endpoint values (Horizon, Soroban RPC, Friendbot, passphrase, network ID) and how to configure them in your client.

## Known behavior (summary only)

The public testnet endpoints are shared infrastructure. In practice you should expect:

- **Per-IP request-rate limits** on both Horizon and Soroban RPC. Sustained request rates above a modest threshold (on the order of a few requests per second per IP for typical REST polling, and lower for expensive Soroban RPC methods such as `simulateTransaction` and `getEvents`) will be throttled.
- **Burst tolerance is limited.** Short spikes may be absorbed, but they are not guaranteed. Do not assume a fixed burst budget.
- **Method/endpoint weighting.** Expensive operations (e.g. Soroban simulation, event queries over wide ledger ranges, Horizon endpoints that scan large result sets) are throttled more aggressively than cheap lookups.
- **Shared-IP effects.** CI runners, NAT gateways, and cloud egress IPs are frequently shared across many users. You may be throttled because of traffic from *other* tenants on the same IP, not just your own.
- **Limits can tighten during incidents or high load**, and may be relaxed again afterwards.

Because these numbers drift, this document intentionally does **not** hard-code them. Use the official documentation as the source of truth:

- **Horizon rate limits:** <https://developers.stellar.org/docs/data/apis/horizon> (see the "Rate limiting" / "Errors" sections of the Horizon API docs)
- **Soroban RPC rate limits:** <https://developers.stellar.org/docs/data/apis/rpc> (see the Soroban RPC API reference and its rate-limit/error guidance)
- **Stellar developer docs hub:** <https://developers.stellar.org/docs>

If you need guaranteed throughput, do not rely on the public testnet endpoints — see [High-volume automated testing](#high-volume-automated-testing) below.

## Handling HTTP 429 and `Retry-After`

When you exceed a limit, the public endpoints respond with **HTTP `429 Too Many Requests`**. Depending on the service and the throttling layer, the response may include a **`Retry-After`** header (either a number of seconds or an HTTP-date).

Recommended handling:

1. **Detect `429` explicitly** in your HTTP client and treat it as a retryable condition — not as a fatal error and not as a "transaction failed" result.
2. **Honor `Retry-After` when present.** Wait at least the indicated duration before retrying. Do not retry immediately, and do not retry in a tight loop.
3. **If `Retry-After` is absent**, fall back to exponential backoff with jitter (see below).
4. **Cap total retries and total wait time** so a throttled call cannot hang your test suite indefinitely. Surface a clear error if the cap is exceeded.
5. **Do not treat a `429` on transaction submission as proof the transaction was rejected.** The submission may not have been processed at all, or it may have been accepted and the response throttled. Re-check the transaction status (by hash) or account sequence before resubmitting, to avoid duplicate submissions.
6. **Log the throttling event** (endpoint, status, `Retry-After`, timestamp) so you can distinguish throttling from real failures when debugging CI.

## Practical integrator guidance

### Exponential backoff with jitter

Use exponential backoff with **full jitter** for all retryable failures (`429`, `5xx`, connection resets, timeouts). A simple pattern:

```text
base   = 0.5s
cap    = 30s
attempt = 0

on retryable error:
    delay = min(cap, base * 2^attempt)
    sleep(random_uniform(0, delay))   # full jitter
    attempt += 1
```

Jitter matters: without it, many CI jobs that hit a limit at the same moment will retry in lockstep and keep the endpoint saturated.

If a `Retry-After` header is present, use `max(retryAfter, jitteredBackoff)` rather than ignoring it.

### Cache immutable responses

Much of what automated tests fetch from testnet is immutable once written:

- **Ledgers and transactions** (by sequence or hash) never change after they are included in a ledger.
- **Transaction results** and **ledger headers** are immutable.
- **Contract WASM / ledger entries at a fixed ledger sequence** are immutable.

Cache these locally (in-memory, on disk, or in your CI cache) keyed by the identifying value (ledger sequence, transaction hash, ledger key + sequence). This dramatically reduces request volume for test suites that repeatedly assert on the same historical state.

Do **not** cache mutable state such as account balances, account sequence numbers, or current ledger height — those must be re-fetched.

### Batch and paginate efficiently

- **Horizon:** use the largest reasonable `limit` on collection endpoints instead of many small requests, and follow `next` links rather than re-querying from the start. Prefer filtered queries (e.g. by account or ledger) over broad scans.
- **Soroban RPC:** batch independent reads where the API supports it, and avoid `getEvents` queries over very wide ledger ranges — narrow the `startLedger`/filters instead.
- **Poll less often.** Polling every few hundred milliseconds for ledger close or transaction inclusion is a common cause of self-inflicted throttling. Ledgers close roughly every 5 seconds on testnet; polling at or slightly above that cadence is usually sufficient. Use streaming/subscription mechanisms where available instead of tight polling loops.

### High-volume automated testing

For test suites that generate significant traffic — load tests, fuzzing, large integration matrices, or many parallel CI jobs — **do not point them at the public testnet endpoints**. Instead:

- **Run a local network** (e.g. a local Stellar Core + Horizon + Soroban RPC stack, or the Stellar Quickstart image) and point your tests at it. This gives you full control over throughput and removes any dependency on public limits.
- **Use a private/dedicated RPC or Horizon instance** if you need testnet-like state at higher volume.
- **Use mocks or recorded fixtures** for tests that only need deterministic responses and do not require live network state.
- **Isolate CI egress IPs** where possible, and stagger scheduled jobs so parallel pipelines do not all hit the public endpoints at once.

If you must use the public endpoints at volume, keep concurrency low, back off aggressively, and expect to be throttled.

## Related documentation

- [network-config.md](./network-config.md) — testnet endpoint URLs, passphrase, and network configuration values.
- [faucet/rate-limit-workaround-etiquette.md](./faucet/rate-limit-workaround-etiquette.md) — etiquette and workarounds for Friendbot/faucet rate limits.
- [integration/rate-of-change-expectations.md](./integration/rate-of-change-expectations.md) — what integrators should expect regarding the pace of change on testnet.

## Summary checklist

- [ ] Handle `429` as retryable and honor `Retry-After`.
- [ ] Use exponential backoff with jitter and a retry cap.
- [ ] Cache immutable responses (ledgers, transactions, fixed-sequence state).
- [ ] Batch/paginate efficiently and avoid tight polling loops.
- [ ] Use a local network, private RPC, or mocks for high-volume tests.
- [ ] Check the official Horizon and Soroban RPC docs for current limits — they change without notice.