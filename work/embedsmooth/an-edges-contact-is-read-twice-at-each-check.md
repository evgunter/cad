---
id: an-edges-contact-is-read-twice-at-each-check
kind: issue
title: An edge's contact is read twice at each check
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Checking an edge reads the class of its two faces' contact over the whole
edge twice, with the same reader on the same faces:

- `certify::run_checks` through `certify::edge_contact` and
  `dihedral::pair_contact_class`;
- the wedge fold, through `WedgeWalk::spanned`.

Both end in `WedgeWalk::contact_class` and `contact::contact_over`. Counted
with callgrind on 2026-12-22's main with PRs 9822, 9823 and 9824 merged:

| scenario | reads | all reads' share | the second's share |
|---|---|---|---|
| `validate`, a washer, 20 iterations | 176 = 88 + 88 | 34% | 17% |
| `revolve`, a washer, 10 iterations | 160 = 80 + 80 | 40% | 20% |

Reading it once and handing the class on would take about a sixth off
`validate` and a fifth off `revolve`. To settle first: whether the two ask
the same question on every edge. The first passes a reach and a crease flag
from the certificate; the second takes them from the walk's own stations, and
reads the convexity as well.

`revolve` is still 1.3 times the instructions it took on 2026-12-20, before
PR 9514's whole-edge reader; this is the largest part of what is left.
(PERF orchestrator, from the daily speed job)

## Counted on ball ∪ rod (SECT, 2026-12-24)

One boolean, unit ball ∪ a rod off its axis, asks `contact::identity_over`
about its spline edges 44 times, and there are 4 distinct arcs (the same
walls and the same ends, by a hash of the inputs): 11 reads each, 3.4 of the
operation's 27.1 × 10⁹ instructions. So the repeats are across an operation's
checks as well as within one. `[one-way.places]` has a fact kept with its
support. (SECT orchestrator)
