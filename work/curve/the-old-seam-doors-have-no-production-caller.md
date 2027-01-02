---
id: the-old-seam-doors-have-no-production-caller
kind: issue
title: The old seam doors (Ellipse::seamed_near, seamed_toward, Curve3::seamed_near) have no production caller: move them behind test support or keep them as fixture doors
status: open
opened: 2026-12-13
priority: P3
cost: C
refs: [9138]
---


## Finding

From `conic/quarter-turn` (PR 9138, review note MINOR-4). `chord_arc`
(`crates/topo/src/chord_join.rs`) now seams a section's arcs by
`geom::Ellipse::seamed_across`, and was the one production caller of the
per-arc seam doors. `Ellipse::seamed_near` and `Ellipse::seamed_toward`
(`crates/geom/src/curves/conic.rs`) and `Curve3::seamed_near`
(`crates/geom/src/curves.rs:330`) are public and now called only by each
other and by tests, where they re-seam fixtures. `conic/anchor` (PR 9159)
changes what they do on an ellipse held on its arc.

Every remaining caller, as of merge base `origin/main` on 2026-12-13:

- `crates/geom/src/curves/conic.rs`: `seamed_near` → `seamed_toward`
  (1746); tests 2083, 2547, 2554, 2662, 2667, 2695, 2835, 2911, 2999,
  3043, 3097, 3210.
- `crates/geom/src/curves.rs`: `Curve3::seamed_near` → `Ellipse::seamed_near`
  (330); tests 2791, 2822.
- `crates/geom/src/curves/conic/door_rows.rs`: 128, 177.
- `crates/geom/src/cover/tests/held_arc_rows.rs`: 77, 81.
- `crates/geom-brep/src/curve_pair/far_graze_rows.rs`: 73.
- `crates/topo/src/injective.rs` (its test module): 40679, 40718, 40723,
  40741, 40892, 40907.

Swept with `grep -rn '\.seamed_near(\|\.seamed_toward('` over `crates`,
`demos`, `tools` and `benches`; a call through a function pointer or a
re-export would not match, and none was looked for.

## What a fix needs

Decide whether the doors move behind `test-support` (a fixture re-seam
door, `#[cfg(any(test, feature = "test-support"))]`) or stay public as
fixture doors, documented as such. Either way nothing in production may
call them to seam a section's arc: two arcs of one conic seamed by them
can be stated a rounded quarter turn apart
(`work/conic/a-sections-two-arcs-seamed-a-quarter-turn-apart-are-two-statements-a-rounding-apart.md`).
Settle after `conic/anchor` lands, whose semantics for an arc-held
ellipse the decision has to read.

## 2026-12-24: the new door picks nothing either (BOXFINISH)

No shipped section reaches `Ellipse::seamed_across`'s two picks (ledger row
F52). `chord_arc` hands it a plane's section of a wall, which is held on its
arc, and one held so is returned as it is. Since PR 11604 no section at all is
minted at its centre: two equal cylinders' ellipses
(`CylinderCylinderPose::bisector_ellipses`), which did not go through
`chord_arc`, are held on their arcs too. Measured by turning both picks round and
counting them: none in 96 splits, 48 Booleans of a rod with a tilted
block, and 36 of two crossed rods of one radius, nor in second cuts of them. So whoever moves the old
doors can take this one with them.
