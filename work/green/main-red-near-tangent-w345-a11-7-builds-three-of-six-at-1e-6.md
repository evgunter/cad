---
id: main-red-near-tangent-w345-a11-7-builds-three-of-six-at-1e-6
kind: issue
title: Main red at 1e-6: near_tangent_pierce_poses' edge witness w345 nt e1 a11.7 d-1e-7 builds 3 of 6 runs where 5 are wanted
status: open
opened: 2026-12-23
---

## Finding

`sweep::all near_tangent_pierce_poses::the_edge_and_twin_witnesses_build`
(`crates/sweep/tests/near_tangent_pierce_poses.rs:625`, fast set) fails at
ε = 1e-6:

```
w345 nt e1 a11.7 d-1e-7: 3 of 6 built, 5 wanted:
```

No run answers wrongly: the list after the colon, of runs that build a
wrong body, is empty. Two runs that built are refused.

Seen on 2026-12-23 by EMBEDGATE's speed lane on two trees: main with PR
10109 merged into it, and main with PR 10147. Neither touches a boolean's
path: the one keeps readings inside the embedding question, which main
does not ask of a boolean's result, and the other changes tests alone. PR
9891's comments report it too. It passes at 1e-9 on both
trees, and at 1e-12 on the second, the one asked.

Not bisected, and not read which refusal the two runs end in. The row was
last touched by `6d378c682a` (PR 10082, the same day), which re-pinned
another pose of the file at 1e-6
(`main-red-near-tangent-pierce-poses-w60-a4-census-undecidable-at-1e-6`).
