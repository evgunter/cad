---
id: main-red-the-rim-arc-row-pins-a-margin-main-no-longer-reads
kind: issue
title: main red at 1e-6: a_rim_arc_beside_a_bent_spline_wall_is_taken_on_the_cylinder pins a margin that main no longer reads
status: closed
opened: 2026-12-26
closed: 2026-12-27
---

At ε 1e-6, `crates/sweep/tests/a_rim_arc_on_a_cylinder_beside_a_spline_wall.rs`
pins the refusal by its margin, `1.397e-6`, and the union now reads
`1.4707122796846742e-6` in the same typed refusal (`PierceCurvature`, in band).
Red on main alone at `ed3a3f3607` and at `9039b19821` with PR 10955's branch,
by the same margin. Which change moved the margin was not looked for.

At 1e-9 and 1.37e-12 the row passes.

The closed row
`work/green/main-red-a-rim-arc-beside-a-bent-spline-wall-escalates-pierce-curvature.md`
says why the refusal is right there.

**Done when** the change that moved the margin is named and is right, and the
row pins what main reads.

## Closed (2026-12-27): re-blessed to main, two deliberate moves

Red on main `dc7e37f3b0d` at ε 1e-6 alone (GREEN, lane A, round 11,
locally); it passes at the default ε and at 1.37e-12. Two moves, each
bisected on main's first parents at 1e-6:

1. **EMBEDSMOOTH's PR 10554** (`d921a8adcb1`, "a lofted wall's crossing arm
   is read at a collapsed corner and at a rim it bends hard at"): the margin
   went from `1.397e-6` to `1.471e-6` (green at `5a586bb6c42`, #10901). The
   PR tightens the curvature that a lofted wall's chart cells bound, so the
   sector side's curvature charge is smaller and its margin wider.
2. **SCALAR's PR 11189** (`eae56d2bf8a`, "held margins answer the side the
   bound shows"): the margin is now the enclosure `[1.4707e-6, ∞)`, which the
   row's reader (`in_band_on`, a number strictly inside the band) reads as
   no reading (still a number at `f1e847bd103`, #11242, the merge before).
   The PR enters this charge as
   the bound it is (`Margin::held(sagitta_charge(..)).lower_bound()`, in the
   `SectorSideCurved` read), so it says the shown side and no more.

Both are what their PRs set out to do, and the refusal, its predicate and its
band are unchanged. GREEN's round 11 PR re-blesses the row by the enclosure's
floor: a new reader beside the old, `lower_bound_in_band_on`
(`crates/sweep/tests/common/escalation.rs`), takes an enclosure open above
whose floor is strictly inside its band, and the row pins
`≥ 1.471e-6 in Band { zero: 1e-6, escalate: 9.999999999999999e-6 }` in both
orders. Not from nearpoint: neither move is a nearpoint PR, and the row read
`1.471e-6` on the 12-25 nightly `977a256b551`, after nearpoint's PRs 10179,
10189, 10193 and 10382.
