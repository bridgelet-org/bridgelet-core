# Testnet RPC and Transaction Timeouts

Public testnet is a best-effort resource. The SDF endpoint
`https://soroban-testnet.stellar.org` and Horizon at
`https://horizon-testnet.stellar.org` are occasionally slower or less reliable
than a production endpoint. Ledgers close roughly every five seconds, but an
integration call can take considerably longer than one ledger close.

This page gives **starting settings for consuming code and integration tests
that target testnet**. They are operational defaults, not a measured SLA, and
they are deliberately more forgiving than a latency-tuned mainnet client would
be. They do not change contract code, deploy scripts, or CI.

> **Do not copy these values into a mainnet client, or a mainnet profile into
> testnet.** This repository records no exact mainnet endpoints or client
> settings; see
> [`../docs/comparison-with-mainnet-plans.md`](../docs/comparison-with-mainnet-plans.md).
> Keep separate profiles and assert the passphrase (`Test SDF Network ;
> September 2015`) and RPC URL at startup so a testnet retry policy cannot be
> applied to a different network.

---

## The three numbers to set

A timeout and a retry are different controls:

- a **per-attempt timeout** bounds one HTTP request;
- an **operation deadline** bounds the whole read → sign → simulate → submit →
  confirm sequence;
- a **retry budget** says how many times an attempt may be repeated.

Set all three. A short per-attempt timeout with unlimited retries is worse than
one generous attempt: it hammers a shared public endpoint and still has no
predictable wall-clock bound.

---

## Recommended starting values

| Setting | Testnet value | Notes |
|---|---|---|
| HTTP connect timeout | **5 s** |DNS/TCP/TLS only. If your client exposes a single total timeout instead, use 15 s for ordinary RPC calls. |
| RPC read/simulate response timeout | **10 s per attempt** | `getNetwork`, `getLatestLedger`, `getLedgerEntries`, `simulateTransaction`, `getTransaction`, Horizon account/balance reads. |
| Wide-history read timeout | **20 s per attempt** | `getEvents` over a large ledger range, long Horizon history queries. Narrow the range before raising this further. |
| `sendTransaction` response timeout | **15 s per attempt** | This bounds the HTTP response only. A timeout here means **unknown outcome**, not failed transaction. |
| `getTransaction` poll interval | **2 s initially, up to 5 s** | Poll by transaction hash; do not use a fixed sleep as a synchronisation primitive. |
| Confirmation deadline | **60 s default; 90 s when degraded** | Time from submit to `SUCCESS`/`FAILED`. Typical calls finish in 5–15 s, but testnet occasionally takes 30 s+. |
| Read-only integration deadline | **45 s** | Covers one read attempt plus a bounded retry. Health monitors keep the separate 30 s cycle in [`../monitoring/uptime-check-spec.md`](../monitoring/uptime-check-spec.md). |
| Write integration deadline | **90 s** | Covers fresh state read, signature, simulation, submission, and confirmation for one logical step. |
| Retry budget (idempotent reads) | **3 attempts total** (initial + 2 retries) | Applies across *all* fallback endpoints combined, not once per endpoint. |
| Retry backoff | **1 s, then 3 s**, plus 0–500 ms jitter | Do not retry in a tight loop. Respect a longer `Retry-After` when present. |
| Rate-limit backoff (429) | **≥5 s, then ≥15 s** | Or `Retry-After`, whichever is longer. Reduce concurrency rather than raising the attempt count. |

These values extend the latency budget in
[`../examples/integration-test-harness-notes.md`](../examples/integration-test-harness-notes.md):
budget around 15 s for a state-changing step, but allow a much larger hard
deadline before reporting failure.

### Why not shorter timeouts?

A read that times out after 2 s during ledger close will look broken even
though it simply arrived at an inconvenient moment. A submission that times out
early is *worse*: the transaction may already be in the queue, so the client
now has an ambiguous result. Longer single-attempt timeouts plus a bounded
retry budget produce fewer ambiguous submissions and less load on the shared
endpoint.

---

## Applying the settings in code

Where the SDK exposes a per-request timeout, set it explicitly. Do not assume a
library default; for example, recent `@stellar/stellar-sdk` versions document
`rpc.Server`'s `timeout` option as defaulting to `0` (no timeout). Check the
installed version and set the equivalent option.

```ts
import { Horizon, rpc, Networks } from "@stellar/stellar-sdk";

export const TESTNET_TIMEOUTS = {
  connectMs: 5_000,
  requestMs: 10_000,
  eventsRequestMs: 20_000,
  submitMs: 15_000,
  confirmPollMs: 2_000,
  confirmPollMaxMs: 5_000,
  confirmDeadlineMs: 60_000,
  readDeadlineMs: 45_000,
  writeDeadlineMs: 90_000,
  attempts: 3,
  backoffMs: [1_000, 3_000],
  jitterMs: 500,
} as const;

const soroban = new rpc.Server(
  "https://soroban-testnet.stellar.org",
  { timeout: TESTNET_TIMEOUTS.requestMs }, // verify option in your SDK version
);
const horizon = new Horizon.Server("https://horizon-testnet.stellar.org");

// Guard against an accidental mainnet configuration.
if (Networks.TESTNET !== "Test SDF Network ; September 2015") {
  throw new Error("unexpected testnet passphrase");
}
```

If a call site cannot accept a timeout option, wrap it with an operation-level
deadline. This bounds how long your test waits; it does **not** cancel the
underlying request, so prefer the SDK's own cancellation support when
available.

```ts
function withDeadline<T>(
  work: Promise<T>,
  ms: number,
  label: string,
): Promise<T> {
  let timer: ReturnType<typeof setTimeout>;
  const timeout = new Promise<never>((_, reject) => {
    timer = setTimeout(
      () => reject(new Error(`${label} timed out after ${ms}ms`)),
      ms,
    );
  });
  return Promise.race([work, timeout]).finally(() => clearTimeout(timer));
}

function retryDelay(attempt: number): number {
  const base = TESTNET_TIMEOUTS.backoffMs[attempt - 1] ?? 3_000;
  return base + Math.floor(Math.random() * TESTNET_TIMEOUTS.jitterMs);
}

async function withReadRetry<T>(
  op: () => Promise<T>,
  label = "testnet read",
): Promise<T> {
  const deadline = Date.now() + TESTNET_TIMEOUTS.readDeadlineMs;
  let lastError: unknown;

  for (let attempt = 1; attempt <= TESTNET_TIMEOUTS.attempts; attempt++) {
    const remaining = deadline - Date.now();
    if (remaining <= 0) break;

    try {
      return await withDeadline(op(), Math.min(TESTNET_TIMEOUTS.requestMs, remaining), label);
    } catch (err) {
      lastError = err;
      const delay = attempt < TESTNET_TIMEOUTS.attempts ? retryDelay(attempt) : 0;
      if (delay > 0 && Date.now() + delay < deadline) {
        await new Promise((resolve) => setTimeout(resolve, delay));
      }
    }
  }

  throw lastError ?? new Error(`${label} deadline exceeded`);
}
```

Use `withReadRetry` only for idempotent operations. It must not wrap
`sendTransaction` or a freshly signed sweep: see
[Writes: never blind-retry](#writes-never-blind-retry).

### Ad-hoc probes

For a manual probe while diagnosing slowness, bound `curl` explicitly:

```bash
RPC=${STELLAR_SOROBAN_RPC_URL:-https://soroban-testnet.stellar.org}

curl --connect-timeout 5 --max-time 10 -sS -X POST "$RPC" \
  -H 'Content-Type: application/json' \
  -d '{"jsonrpc":"2.0","id":1,"method":"getLatestLedger"}'
```

Record the endpoint, UTC time, exact error, and last good ledger before
changing settings. A wrapper timeout is evidence of slowness, not proof of an
outage; see [`../runbooks/rpc-outage.md`](../runbooks/rpc-outage.md).

---

## What is safe to retry

| Failure | Retry? | Action |
|---|---|---|
| DNS/TLS/connection reset, empty or dropped HTTP response on a **read** | Yes | Retry with the bounded budget and backoff above. |
| Per-attempt timeout on a **read** or `simulateTransaction` | Yes | Retry with bounded backoff; simulation has no on-chain side effect. |
| HTTP 5xx / `502` / `503` / `504` on a read | Yes | Retry with bounded backoff and jitter. Check the status page if it persists. |
| HTTP 429 or an explicit throttle message | Yes, slowly | Honour `Retry-After`; otherwise wait ≥5 s then ≥15 s. Lower concurrency. Never use a proxy to evade a limit. |
| RPC `TRY_AGAIN_LATER` on submission | Carefully | Retain the hash, check `getTransaction`, then resubmit the **same signed envelope** at most once after a short backoff. Never rebuild from a cached nonce. |
| `sendTransaction` timeout or dropped connection | **No blind retry** | Treat as **unknown**. Resolve the hash on a healthy endpoint before deciding anything. |
| `DUPLICATE` on submission | No | The transaction is already queued. Poll by hash. |
| `getTransaction` returns `NOT_FOUND` before the deadline | Keep polling | `NOT_FOUND` is not `FAILED`. At the deadline, report `unknown`. |
| `getTransaction` returns `SUCCESS` or `FAILED` | No | Transaction is resolved. Reconcile state before a new logical attempt. |
| 4xx, malformed request, decode error, wrong passphrase or contract ID, contract error/trap | No | Fix the cause. Repeating the same request cannot change it. See [`../examples/error-handling.md`](../examples/error-handling.md). |
| Latest ledger sequence lower than the cached value | No | Treat as a testnet reset, not a transient failure. See [`../policies/reset-policy.md`](../policies/reset-policy.md). |

Apply one **shared** attempt budget when using fallbacks from
[`rpc-fallback.md`](rpc-fallback.md). Three attempts on the primary plus three
on each fallback is six or nine requests, not a three-attempt budget.

### Writes: never blind-retry

A timeout does not release a nonce or prove that a transaction failed. For any
state-changing call:

1. Keep the transaction hash, nonce, endpoint, and UTC time.
2. Keep the per-controller lock until the outcome is resolved.
3. Query `getTransaction` by hash on a healthy endpoint until `SUCCESS` or
   `FAILED`, or until the confirmation deadline. On timeout, report `unknown`.
4. Read on-chain state (`get_status`, `get_nonce`, balances) before any new
   logical attempt.
5. Only then re-read nonce, re-simulate, and submit a **new** transaction if the
   first one genuinely missed. Cap this at 2–3 logical attempts for the whole
   test step.

This is the same rule as
[`../examples/idempotency-considerations.md`](../examples/idempotency-considerations.md)
and [`../runbooks/nonce-desync.md`](../runbooks/nonce-desync.md). It is stricter
than the retry rule for reads because a fresh signature or sequence number is
not a harmless duplicate.

---

## Test-suite checklist

- [ ] Separate testnet and mainnet config profiles; assert passphrase and URL at startup.
- [ ] Set an explicit connect timeout, per-request timeout, and operation deadline; do not rely on SDK defaults.
- [ ] Use a 60 s confirmation deadline (90 s when deliberately degraded); never fail a transaction solely because a poll timed out.
- [ ] Apply at most 3 attempts with 1 s / 3 s backoff plus jitter, counted across all endpoints.
- [ ] Honour `Retry-After` on 429 and reduce concurrency instead of increasing retries.
- [ ] Poll conditions (`SUCCESS`, `FAILED`, expiry, balance change) by deadline; no fixed sleeps as synchronisation.
- [ ] Keep writes serialized per controller and retain the hash for every submission.
- [ ] On timeout, log `unknown`, endpoint, ledger, hash, nonce, and exact error; preserve queues and pending intents.
- [ ] Stop and re-verify IDs on a decreasing ledger or contract-not-found error; do not retry through a reset.
- [ ] Distinguish *slow* from *wrong* before increasing timeouts: a retry that makes a genuinely broken test pass is worse than a failure.

---

## Related

- [`network.toml`](network.toml): passphrase and endpoint values
- [`rpc-fallback.md`](rpc-fallback.md): alternative RPC endpoints and read failover
- [`../examples/integration-test-harness-notes.md`](../examples/integration-test-harness-notes.md): live-testnet latency budget and suite etiquette
- [`../integration/simulate-before-submit.md`](../integration/simulate-before-submit.md): pre-flight and bounded write attempts
- [`../runbooks/rpc-outage.md`](../runbooks/rpc-outage.md): containing a broader RPC/Horizon outage
- [`../docs/comparison-with-mainnet-plans.md`](../docs/comparison-with-mainnet-plans.md): why these settings must not be inferred for mainnet
