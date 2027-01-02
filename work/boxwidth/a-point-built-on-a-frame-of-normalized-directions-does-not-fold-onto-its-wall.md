---
id: a-point-built-on-a-frame-of-normalized-directions-does-not-fold-onto-its-wall
kind: issue
title: A point built on a cylinder or sphere whose frame is made of normalized f64 directions is not proven on it over a box on the radius: the gap's numerator does not fold where the frame's axes are unit only to rounding
status: open
opened: 2026-11-22
priority: P2
cost: M
---

Found by the review of PR 7370 (`boxfinish/radial-readers`), measured
again by the lane. The rationalized gap (`geom_core::radius_gap`)
reads a point built at `c + r·x` as the zero form over a box on `r`
because its numerator `w·w − r²` is `r²·(x·x) − r²` and `x·x` is `1`
in the tier. That holds where the chart's frame is exactly orthonormal
in the form: an axis-aligned frame, the tilt `(0.6, 0, 0.8)`,
`(0, 1, 0)` (measured: proven Zero at every box width, for the chart's
own `eval`, the sphere's, and `c + r·u_ref + h·axis`). It does not hold
on a frame made of `normalize()`d `f64` directions, which is how a
hole on a tilted face arrives: its axes are unit only to rounding, the
numerator keeps a residue of the radius's box, and the reading is that
box's enclosure, not a theorem.

**Measured** (`crates/geom-brep/src/pcurve_cache/radial_reader_rows.rs`
`a_point_built_on_a_normalized_tilt_is_not_proven_on_it_over_a_box`,
which pins it; frame from `(0.1, −0.2, 1)` and `(1, 0, −0.1)`
normalized, the cylinder's `eval(0.7, 0.4)`, radius boxed about `0.3`):

| box half-width | the gap | the direct `‖w‖ − R` |
|---|---|---|
| 0.1 | undecided, `[0, 0.318]` | undecided, `[0, 0.207]` |
| 1e-3 | undecided, `[0, 2.068e-3]` | undecided, `[0, 2.061e-3]` |
| 1e-6 … 5e-10 | undecided, same to four digits | undecided |
| 2.5e-10 | Zero, unproven | Zero, unproven |

So neither spelling proves it, both enter the band at the same box
width, and the gap's enclosure is the wider one only over a wide box
(a second-order term in the box's width). The reviewer's probe
(`origin/boxfinish/review-radial-readers`, P6) found the same on the
circle carrier's `eval` and on `c + r·(axis × u_ref) + h·axis`, the
last on the exact tilt too (`axis × u_ref` of two exact literals is
not unit in the form).

**Where the cure probably lives:** ONEHOME's frame work
(`docs/DESIGN-FORK-LOG.md` rows 274 and 295: a carrier's frame held as
a rigid-motion witness), which would let a frame state its
orthonormality as a fact of the form and not of its rounding.

**The tests that say it is closed.** The pinned row above turns: a
point built on a cylinder or a sphere whose frame is a rigid motion of
normalized directions reads a proven Zero at `Sym<Interval>` over a
box on the radius.

## Parked on the read door (2026-12-06)

ERROR-DESIGN E12 (Ev, PR 7852): over a box a read encloses the
value's expression, and no site is re-spelled for the box's sake. This
row schedules a re-spelling, so it waits for the door and is re-judged
with it: whether the defect is still there with the door on, and
whether what remains is the door's or the site's
(`sites-re-spelled-for-a-boxs-sake-are-not-re-judged-once-a-read-encloses-the-expression`).

## Re-judged with the read door on (2026-12-23): still there, and the site's

Measured on PR 9973 by a scratch probe at `Sym<Interval>` with one
parameter boxed: the value's own interval, the read door's enclosure
(`door_bracket`, what a decision's sign is read on) and the members'
range at `f64` (401 samples).
The pinned frame, the radius `0.3 ± h`: the door reads the gap
`±6.7e-6` at `h = 1e-3` (the value `±2.1e-3`) and `±0.19` at `h = 0.1`,
against members of zero. The width falls with the square of the box
instead of the box, so the reading enters the band about
`h = 1e-5` (`±6.7e-10`) and not `2.5e-10`, and is still a measured zero there and undecided above it. No spelling of the gap
changes that. The cure is where this row puts it, a frame that states
its orthonormality.
