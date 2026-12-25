---
id: which-way-two-arcs-of-one-circle-run-divides-a-boxed-radius-by-itself
kind: issue
title: A hole whose radius is boxed from 1 cm to 49 cm is refused, because which way its two arcs run divides the radius by itself
status: open
opened: 2026-12-25
priority: P2
cost: E
---


**What.** A circle is stored as two half arcs. A finish asks whether the two meet anywhere but at their shared ends, reads
that they lie on one circle, and then reads whether they run the same way round it: `EdgePairPose::Sense`, asked by
`sense` in `conics_in_one_plane` (`crates/geom-brep/src/curve_pair/pose.rs`). The reading is the cosine between
`normalize(axis_a · (r · r))` and `normalize(axis_b · (r · r))`, times an arm. Over a box on the radius each normalised
vector divides `r²` by itself, so the cosine is known only to `(r_hi / r_lo)⁴` either way.

**Measured**, a circle hole of radius `0.25 ± h` in a 2 × 2 plate, at `Sym<Interval>` under the shipped rules and ε =
1e-9, with the depth fixed at 0.5 and with it boxed `± h`:

| `h` | the finish |
|---|---|
| up to 0.235 | finishes |
| 0.24 | refuses: `LoopSelfMeetingUndecided` on the hole's two arcs, in both caps, the margin in `[1.7e-9, 4.0e6]` |
| from 0.245 | the extrude itself refuses before its finish (`SliverRim`) |

The same at main `073347959b`, where the finish is asked of the taken body, and on the leaf switch's deletion, where the
extrude asks it. So a drive splits such a box, and certifies the halves.

**That the quotient is the cause is read off the code and not shown by a change.** The turn needs no length: the axes are
units, and each semi-axis pair only gives a sign. `axis_a · axis_b` times that sign is the same answer.

Held by `sweep::all a_boxed_plates_volume_holds_every_members_exact_volume`, whose box `r` from 0.01 to 0.49 refuses here at
1e-9; it goes red when the box finishes.
