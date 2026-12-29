---
id: a-random-lofts-turns-miss-two-struts-turns-at-seed-c5030d5426e2ce9f
kind: issue
title: The random lofts' turns read no turn at two struts where the blends turn, at seed 0xc5030d5426e2ce9f, least ε
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
cost: M
pr: 12204
---


## What

`a_lofts_turns_against_its_slices::a_random_lofts_turns_are_the_blends` (`crates/sweep/tests/a_lofts_turns_against_its_slices.rs:322`, slow set), a fuzz row added by LOFTMATCH's PR 10888, failed in the 12-28 nightly (run 52231440220, at ε 1.37e-12) on its seed:

```text
CAD_FUZZ_SEED=0xc5030d5426e2ce9f CAD_FUZZ_EFFORT=1
```

Case 248, n 4, degree 2: struts 1 and 2 of slab 0 read no turn (`[]`), where the blends show two each (cosines of 1.0, `short` from 1.1e-4 to 5.8e-3, one convex and one not).

GREEN lane B replayed that seed locally at the least ε: it fails on main `97d835719df`, at the nightly's own `2d867c8eb8` and at the 12-27 nightly's `654cfd53fa` alike, and passes at another seed. So it is a draw the row has not met before, not a move of a merge: held here, as a fuzz seed is, and not pinned. The row stays on random seeds.

## What would close it

Either the turns are read at those two struts, or the blends' turns there are shown to be within the least ε of none and the row's comparison allows for it. The seed above replays the case.

## Found (2026-12-29)

**The oracle was right, and the kernel missed real turns**, at 1e-9 as at
1.37e-12. The sine between the walls, computed to 50 digits from the sections'
own numbers:

| strut | turns at v | apart along the strut | sine between | walls' width there |
|---|---|---|---|---|
| 1 | 0.7715658, 0.7730617 | 6.0 mm | to -1.000 | 2.7 and 2.1 mm |
| 2 | 0.7730924, 0.7741938 | 4.4 mm | to -0.695 | 0.46 and 3.7 mm |

An edge's cover stopped at pieces 1/1024 of it. Each pair of turns lay in two
adjacent pieces that were left undecided between two crossings of one sign, and
`changes_of` (`crates/geom-brep/src/contact/change.rs`) passed them over in
silence, so the edge read as one crease.

## Closed by

No undecided piece is passed over. A stretch that may hide a turn is read on
until the turns are found, or it is within ε along the edge, or its walls part
by no more than the band, and refuses otherwise (`told`). The same question
answers a wall's point, where the wall is a rounding wide and leans any way: a
wrapped pentagon to a square was refused there as `TurnUndecided` by one
rounding in the last 2^-51 of a strut, and builds.

Held by `a_strut_that_turns_and_turns_back_in_a_thousandth_is_parted_at_both`
(this loft), `two_turns_at_any_spacing_part_a_strut_at_both` and
`a_pentagon_wrapped_to_a_square_has_no_turn`, all beside the row, and by
`two_changes_anywhere_along_an_edge_are_found` in `change.rs`.
