---
id: a-wrong-sense-spline-wall-whose-loops-wind-a-closed-channel-passes-check-6
kind: issue
title: A wrong-sense spline wall whose loops wind a closed channel of its chart passes check 6, and check 10 reads it only by which ray decides first
status: open
opened: 2026-12-20
priority: P1
cost: H
refs: [a-spline-faces-material-side-is-read-by-no-sense-gate]
---


Filed by BOXFINISH's `boxfinish/spline-sense-gate` (PR 9650), from its
review: the residue of check 6's spline reading.

## What

Check 6 reads a spline face's sense against the side its loops'
traversal encodes in the chart (`topo::spline_trim::chart_side`, called
from `validate.rs`'s curved arm in `tier3_local_checks_marked`). Where
that side does not read, the face is exempt
(`ValidationError::CurvedSenseInverted`'s list, `ChartSideUnread`'s
variants). The classes this row holds:

- **A loop that winds a closed channel of its chart**
  (`ChartSideUnread::Chain(NoClosedLift)`), with 0 honest reads in every
  corpus measured so far: any seamless closed wall,
  for example a periodic tube between two rims, whose two rims each run
  once round the chart's closed direction. Its loops bound no chart
  polygon, so no area is read. A wrong-sense wall of that kind passes
  check 6. Check 10 then reads the shell's role through the side
  reader's first deciding ray: refused only where that ray's first
  crossing is the flipped wall (the single-wall evidence on
  `work/boxfinish/a-spline-faces-material-side-is-read-by-no-sense-gate.md`).
  The area that would read it is the strip form `−Σ∮ v du` over the
  rims' lifts, which the cylinder arm reads (`props_chart_area_side`).
  Not built here: no fixture of a closed-channel spline wall was flipped.
- **Rows that do not lift** (`Unlifted`): a loop with an unstored row or
  a missing joint element. Measured on three `Approx` faces of bodies
  that refuse elsewhere (`r1_lane0_e2e::the_interval_seam_refuses_at_every_public_door`,
  `offc_r1_probes::a_skinned_base_approx_face_earns_the_germ_pair_refusal`).
  A body carried at a dual scalar with fitted rows stores none.
- **No lever** (`NoLever`): no tile of the loops' window reads a
  positive area element at the finest depth the reading quarters to, or
  a tile's speeds have no finite bound. A wall with a collapsed side
  reads its side since BOXFINISH's
  `a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it`;
  0 reads over the `sweep` fast set after it, at `f64` and `Interval`.
- **`Undecided` and `Thin`**: an area whose metered enclosure escalates,
  or is decided `Zero` (thinner than the band). `Thin` is the posture
  (no side to hold a bit against), not a gap.

## What would close it

The closed-channel class first: a row that flips one wall of a
seamless closed spline tube and pins check 6's refusal, then the strip
form read for a loop that winds.
