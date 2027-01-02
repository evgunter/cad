---
id: at-1e-6-the-folds-march-gives-two-samples-and-refuses-where-its-two-arcs-are-asked
kind: issue
title: At 1e-6 the fold's march gives the branch two samples and refuses where its row asks for its two arcs, since PR 10853
status: open
opened: 2026-12-28
priority: P2
cost: M
---


`geom-brep::all ssi_limb3_one_arc::the_fold_answers_its_two_arcs_paired_as_the_locus_pairs_them`
(`crates/geom-brep/tests/ssi_limb3_one_arc.rs`) asks the plane × spline door
for the fold's two arcs at L = 1.2w at every ε. At 1e-6 it refuses:

```
the fold at L = 1.2w, ε 1e-6: expected its two arcs, got ssi: the march gave the branch 2 samples, short of the fit's four, and no gap between them halves (0 in the band, 0 not settling where the surfaces cross clearly, 1 settling outside the wall)
```

It is a refusal, not a wrong pairing. At 1e-9 and at the least ε the row holds.

**Since SECTARMS PR 10853** ("A march's exit is the first crossing its locus
meets, on any side", merge `9c4e2be5cbd`): bisected over main's first-parent
merges between the nightlies of 2026-12-26 (`8ac85a28f17`, green) and
2026-12-27 (`654cfd53fab`, red), its first parent `c7b82f58de3` passes and the
merge refuses so. Main `37effee9858` (2026-12-28) refuses the same way. That PR
says it trades some right answers for refusals (195 of 1,620 steps between two
close arms), so this may be one of those: why the gap's middle settles outside
the wall was not looked into.

GREEN (lane C, round 15) pinned the row red at 1e-6 on that refusal, from
`work/green/main-red-the-fold-at-1e-6-gives-its-march-two-samples-where-the-row-expects-two-arcs.md`,
which closes into this row.

## Done when

At 1e-6 the fold answers its two arcs at L = 1.2w, or the row says why that
ε refuses with the reason, and the wrapper comes off.
