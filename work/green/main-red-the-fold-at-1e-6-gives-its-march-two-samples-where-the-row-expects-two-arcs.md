---
id: main-red-the-fold-at-1e-6-gives-its-march-two-samples-where-the-row-expects-two-arcs
kind: issue
title: main red (slow set, ε 1e-6): the fold's march gives two samples where the row expects its two arcs
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-28
pr: 12080
---

`geom-brep::all` `ssi_limb3_one_arc::the_fold_answers_its_two_arcs_paired_as_the_locus_pairs_them`
(`crates/geom-brep/tests/ssi_limb3_one_arc.rs`) fails at ε 1e-6 and passes at 1e-9.
At `L = 1.2w` it expects the fold's two arcs, and the plane × spline door refuses:

> the march gave the branch 2 samples, short of the cubic fit's four, and no gap
> between them halves (0 in the band, 0 not settling where the surfaces cross
> clearly, 1 settling outside the wall)

It fails in the same words on main `c1b0de8e9ad`, with the march's settle as it was
before PR 11815 and with that PR's. It is a refusal and no wrong pairing.

Not looked for: which merge turned it, and why the gap's middle settles outside the
wall.

## Closed 2026-12-28 (GREEN, lane C, PR 12080)

Bisected over main's first-parent merges between the nightlies of 2026-12-26
(`8ac85a28f17`, green at 1e-6) and 2026-12-27 (`654cfd53fab`, red): SECTARMS PR
10853 ("A march's exit is the first crossing its locus meets, on any side",
merge `9c4e2be5cbd`; its first parent `c7b82f58de3` passes). That PR trades some
answers for refusals. Pinned red at 1e-6 on the refusal, and the fix is
SECTARMS's
`work/sectarms/at-1e-6-the-folds-march-gives-two-samples-and-refuses-where-its-two-arcs-are-asked.md` (P2).
The row passes at 1e-9 and at the least ε.
