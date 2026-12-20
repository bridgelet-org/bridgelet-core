# Glossary Cross-Reference Audit

Housekeeping record: confirm that the terms in `testnet/docs/glossary.md` are
cross-linked from the runbooks and examples that use them, so the glossary
does not become an orphaned page.

## Update: `glossary.md` now exists

`testnet/docs/glossary.md` has since been written. Re-running the procedure
below with it in place:

```bash
grep -rli -- "<term>" testnet | xargs grep -L "glossary.md"
```

confirms the original finding: none of the runbooks, examples or other
testnet docs that use these terms linked to the glossary. This pass fixes
that at the entry points readers actually land on first, rather than
threading a link into every one of the ~25 files that mention a given term.

## Links added in this pass

| Location | Link added |
|---|---|
| `testnet/docs/getting-started.md` | Link to the glossary near the top, before the first jargon-heavy section |
| `testnet/docs/faq.md` | Link to the glossary in the intro, since most FAQ answers use glossary terms |
| `testnet/docs/common-misconceptions.md` | Link to the glossary in the intro (the glossary itself names this doc as the natural place to link from) |
| `testnet/runbooks/README.md` | Link to the glossary in the index overview, so anyone starting a runbook finds it first |
| `testnet/examples/README.md` | Link to the glossary in the index overview, so anyone starting an example finds it first |

These five pages are the ones a newcomer reaches before any individual
runbook or example, so linking the glossary there surfaces it regardless of
which specific document someone opens next.

## Candidate terms and current usage

Number of `testnet/` files (case-insensitive substring match) that mention each
term, as a measure of where links would matter. Counted with `grep -rli`.

| Term | Files mentioning it |
|---|---|
| sweep | 70 |
| reserve | 50 |
| nonce | 49 |
| claim | 49 |
| WASM hash | 33 |
| authorized_controller | 27 |
| relayer | 27 |
| passphrase | 27 |
| ephemeral account | 23 |
| SEP-41 | 21 |
| Soroban RPC | 20 |
| Horizon | 16 |
| stroop | 16 |
| Friendbot | 14 |
| locked mode | 11 |
| expiry ledger | 9 |
| recovery address | 9 |
| auth entry | 6 |
| authorized signer | 3 |

(The counts reflect the tree as of this PR; re-run after merging other
pending documentation PRs.)

## Remaining gap

Individual runbooks and examples (e.g. `testnet/runbooks/nonce-desync.md`,
`testnet/examples/signed-sweep-walkthrough.md`) still don't link the glossary
at their own first use of a term — only the two index pages and the three
docs above do. That's a larger, incremental cleanup (one link per file,
reviewed for placement) rather than a single pass, and is left as follow-up
work; the procedure below is unchanged and still applies to it.

## Procedure for the remaining per-document pass

1. List glossary terms:
   ```bash
   grep -E '^(##|###|\*\*)' testnet/docs/glossary.md
   ```
2. For each term, find documents that use it and check whether they link to the
   glossary anchor on the **first** meaningful use:
   ```bash
   term="relayer"
   grep -rli -- "$term" testnet | xargs grep -L "glossary.md"
   ```
   The second command lists files that use the term but never link the glossary.
3. Prioritize runbooks and examples (`testnet/runbooks/`, `testnet/examples/`,
   `testnet/config/`) over registry tables.
4. Add the link (`[relayer](../docs/glossary.md#relayer)`) at the first use in each
   document; do not link every occurrence.
5. Check the other direction: every glossary entry should point to the most useful
   detail document.
6. Record results in the table below as files are updated.

## Audit results table

| Term | Glossary anchor exists | Docs using it | Docs linking glossary | Gaps fixed |
|---|---|---|---|---|
| all terms | yes (`testnet/docs/glossary.md`) | see counts above | `getting-started.md`, `faq.md`, `common-misconceptions.md`, `runbooks/README.md`, `examples/README.md` | 5 entry-point docs linked; per-file links still open, see "Remaining gap" |
