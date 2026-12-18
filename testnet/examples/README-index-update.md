# Testnet Examples Index Update

## Purpose

`testnet/examples/README.md` is the canonical index for every example in this
directory. New examples arrive in batches, so the index has to be treated as a
living document: adding a file without an index row is an incomplete change even
when the example itself is correct.

This file is the recurring tracking note for that maintenance task. It records
the procedure and the last verification so index drift is caught on every pull
request rather than rediscovered later.

## When to update

Update the index in the same pull request whenever you:

- add a `.md` example under `testnet/examples/`;
- rename or remove an existing example;
- change what an example demonstrates, if its current row describes the old flow.

`postman-collection.json` is a companion artifact, not a walkthrough; it is used
alongside the relevant examples instead of being given its own index row.

## Procedure

1. Add the example file, following the existing lowercase, hyphen-separated
   naming pattern (`<workflow>-<variant>.md`).
2. Add a row to the matching section of `testnet/examples/README.md` with a
   relative markdown link to the file, one sentence describing the pattern it
   demonstrates, and its execution profile (`Read-only` or `State-changing`).
3. Cross-link the example from related documents (`testnet/docs/getting-started.md`,
   `testnet/runbooks/README.md`, or `testnet/registry/contract-status.md`) when it
   supersedes an older procedure.
4. Run the completeness check below and record the result in the verification log.

## Completeness check

```bash
for f in testnet/examples/*.md; do
  b=$(basename "$f"); [ "$b" = README.md ] && continue
  grep -q "($b)" testnet/examples/README.md || echo "not indexed: $b"
done
```

The check must print nothing. A filename mentioned only as prose, without the
parenthesised relative link, still counts as unindexed.

## Verification log

| Date | Example files checked (excluding `README.md`) | Result |
|---|---|---|
| 2026-12-18 | 15 | All indexed; check produced no output |

Re-run the check whenever an example is added, renamed or removed, and append a
row here.
