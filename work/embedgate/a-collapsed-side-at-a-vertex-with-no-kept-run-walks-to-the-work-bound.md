---
id: a-collapsed-side-at-a-vertex-with-no-kept-run-walks-to-the-work-bound
kind: issue
title: A collapsed side at a vertex tier 3 keeps no run from walks to the work bound, where its rulings leave in one heading
status: closed
opened: 2026-12-21
priority: P2
refs: [a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate, no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question, tier-3-keeps-no-run-for-the-embedding-question]
closed: 2026-12-21
---


## Finding

`injective::one_heading_at_collapse` and `unturned_at_collapse` refuse `RulingsWithinBand` only where the face holds a run from the collapsed side's vertex (`injective::vertex_run`, off `Facts::vertex_runs`). Their length, `sin θ × run`, needs the run as its lever.

Tier 3 keeps a vertex run only at a vertex it decided: a fan, where more than three edges meet, or a tied vertex. At a collapsed side whose vertex is neither, both readings stay silent. A wall whose rulings leave such a side in one heading then splits its cells to the walk's work bound, as the pinned joint did before `embedgate/area-floor-bound`: about ten minutes of work, ending in `Budget`.

EMBED's `no-run-gates-a-cells-certificate-and-tier-3-keeps-none-for-the-question` and `tier-3-keeps-no-run-for-the-embedding-question` would delete the kept runs. That would silence the two readings everywhere.

**Closed by `embedgate/second-order-collapse` (PR 9743).** The two readings and `RulingsWithinBand` are removed, so no collapsed side refuses by a run any more, kept or not, and nothing reads `vertex_run` at a collapsed side. A wall of this shape now splits until the order-two readings certify it or the walk's budgets refuse it, as any pair does.

## What would settle it

A lever for the readings that is read off the face itself rather than tier 3's kept facts: the face's extent from the side's point, read off its cover. Or the second-order reading (`a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate`), which retires both readings.
