---
id: the-predicate-audits-rows-are-numbered-by-hand-and-collide-at-every-merge
kind: issue
title: The predicate audit's ledger rows are numbered by hand, so units that land together take one number and the later merge renumbers its code
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Each unlogged choice in the kernel cites a row of
`docs/predicate-dimension-audit.md` by its number (`k_stats::choose(..,
"F64")`), and the author takes the next free one. PR 10698 took F64. By
the time it landed main had given F64 to F69 to six other units, so its
row was F69 for a quarter of an hour and then F70, each time in the code,
the page and the PR's body, and the merge conflicted both times.

**What it would take:** a row is cited by a name (`"cone-run-at-apex"`), as
the design pages cite clauses, and the page's rows need no order. Two units
then meet only where both add text at one place of the page.
