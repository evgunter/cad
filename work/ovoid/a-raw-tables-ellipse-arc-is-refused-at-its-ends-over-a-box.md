---
id: a-raw-tables-ellipse-arc-is-refused-at-its-ends-over-a-box
kind: issue
title: Over a box, a raw table's ellipse arc whose centre is off its chord is refused at its ends, which its construction puts on it
status: open
opened: 2027-01-02
priority: P3
---

**The gap.** `build_seg` under `Consistency::Decide` asks of an ellipse arc whether its two vertices lie on
its carrier (`Gate::EllipseEndsOnCarrier`, `check_ellipse_ends`, `crates/profile/src/seg.rs:962`). Over a
box that moves a semi-axis, and the centre with it so that the arc keeps its ends, the answer is
undecided, and the arc is refused. At every member the ends are on it.

Five arcs over the chord from `(c, 0)` to `(-c, 0)`, semi-axes `u` along it and 0.8 ± `w` across it, the
centre at `(0, -v·√(1 − c²/u²))`, band 1e-9:

| `c`, `u` | `w` of 0, 3e-9, 1e-6 | `w` of 1e-3, 1e-2, 1e-1 |
|---|---|---|
| 0.7, 0.7 (a half ellipse) | built | built |
| 0.7, 0.9; 0.7, 1.3; 0.6, 1.0; 0.31, 0.62 | built | refused |

Main and PR 11943's head answer alike. At `w` = 1e-3 the margin is an enclosure from 0 to some 1e-6.
The likely cause, not followed: the root is a number here, rounded, so the two sides do not cancel as
forms, and the intervals lose how the centre and the semi-axis move together.

**Who meets it.** A loop given as a table. A sketch's arcs are its construction's own
(`Consistency::ByConstruction`) and do not ask: two such arcs that share their corners certify over
±1e-3. `boxed_joint_fuzz`'s two-ended row builds its arcs that way for this reason.

**Done when** a table's arc over such a box is built, or the refusal is said where a table is taken in.
