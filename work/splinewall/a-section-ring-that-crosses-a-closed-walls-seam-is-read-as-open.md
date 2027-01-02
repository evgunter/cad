---
id: a-section-ring-that-crosses-a-closed-walls-seam-is-read-as-open
kind: unit
title: A plane's section that goes once round a closed spline wall is listed as open, so a level cut refuses Unpaired and a slab refuses SectionInvariant
status: closed
opened: 2026-12-26
priority: P1
cost: M
refs: [every-driven-boolean-on-a-closed-spline-wall-refuses]
branch: splinewall/seam-ring
closed: 2027-01-02
pr: 11652
---

A level plane cuts a wall closed on one seam in a ring. The section lists the
ring as a component that is `Open`, with ends at the wall's `u` = 0 and 1,
which are one point. Every level cut of a solid of revolution whose side is
one wall refuses so.

## Traced (2026-12-26)

On `splinewall/ovoid-probe` (`613f38050d`, not for merge), by patching. The
patch is the file `crates/step-import/tests/ovoid-traces.patch` there. It tests
"one point" by a raw 1e-9 comparison, and is a trace and no design.

- **The split**, `WallSectionFault::Unpaired`: both crossings at the seam's
  vertex have the foot at the ring's end, and `wall_runs::pair_along` finds no
  foot after the one that rises.
- **Behind it**: `section_loops::whole_conic_principal` gives the section
  plane's frame a direction for a loop of one edge, and knows only conics. On a
  spline ring it panics.
- **The Boolean less a slab**, `SectionInvariant` ("a carried chord would cross
  its component's seat"): in `chord_join::carried_chord_spec` both ends of the
  chord read the same parameter, for the same reason.

Patched, a vase of one wall cuts in 15 s, its halves' volumes 1.044251118 and
2.820884337. The slab builds and measures 3.224672467 ± 4e-6, where four walls
give 3.224672455 ± 8e-6.

## Fix

Find first whether the section can state such a ring as the closed loop it is,
where it is listed (`geom_brep::pair_section`). Each reader would then need no
arm of its own. If it cannot, the readers share one answer to "is this
component round".

## Done when

A solid of revolution clear of its axis whose side is one closed spline wall
splits by a level plane, tilted ones too where the ring clears the caps, and
loses a slab, with volumes against a second path. The SECTARMS row keeps its
other poses.

Review: **single, full**. Shared ground with SPLICE (`chord_join.rs`) and
SECTARMS (`pair_section.rs`).
