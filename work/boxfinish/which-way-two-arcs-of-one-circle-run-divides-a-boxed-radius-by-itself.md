---
id: which-way-two-arcs-of-one-circle-run-divides-a-boxed-radius-by-itself
kind: issue
title: A hole whose radius is boxed from 1 cm to 49 cm is refused, because which way its two arcs run divides the radius by itself
status: closed
opened: 2026-12-25
closed: 2026-12-25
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

Measured with main at `073347959b`, where the finish was asked of the extruded body (`topo::take`), and the same on the leaf
switch's deletion, where the extrude asks it.

**The cause, shown by the change.** Which way a conic runs is its axis alone. A semi-axis is a `Size`, positive at every
member, so its product turned nothing and only widened the cosine.

## Closed (2026-12-25)

The sense is read off the two axes (PR 11023). Held by `geom-brep`
`curve_pair::two_arc_rows::two_halves_of_a_circle_are_read_over_a_wide_box_of_its_radius`, red with the product put back.

A plate with one hole of radius `0.25 ± h` and its extrude, driven as a document (depth `0.5 ± 1e-6` m, at most 8 deep) on
the deletion, with every drive certifying the whole box:

| `h` | leaves and time before | after | main, which finishes no body there |
|---|---|---|---|
| 0.235 | 1, 0.6 s | 1, 0.6 s | 1, 0.3 s |
| 0.24 | 2, 9.6 s | 1, 0.6 s | 1, 0.3 s |
| 0.244 | 5, 35 s | 1, 0.6 s | 1, 0.3 s |
| 0.246 | 11, 56 to 64 s | 2, 1.2 s | 2, 0.8 s |

The time before was the search that runs once this reading refuses
(`after-two-arcs-are-left-unread-over-a-box-a-search-spends-seconds-and-settles-nothing`).
