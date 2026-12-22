---
id: a-wrong-sense-spline-wall-whose-loops-wind-a-closed-channel-passes-check-6
kind: issue
title: A wrong-sense spline wall whose loops wind a closed channel of its chart passes check 6, and check 10 reads it only by which ray decides first
status: closed
opened: 2026-12-20
priority: P1
cost: H
refs: [a-spline-faces-material-side-is-read-by-no-sense-gate]
closed: 2026-12-21
pr: 9729
branch: restfront/spline-closed-channel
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
- **No lever** (`NoLever`) and **a fold** (`Fold`): no bound on the
  loops' metric width, or a tile with no area element off every
  collapsed side (`ChartSideUnread`'s docs list each cause). A wall
  with a collapsed side reads its side since BOXFINISH's
  `a-spline-wall-with-a-collapsed-side-reads-no-lever-so-check-6-exempts-it`
  (PR 9698).
- **`Undecided` and `Thin`**: an area whose metered enclosure escalates,
  or is decided `Zero` (thinner than the band). `Thin` is the posture
  (no side to hold a bit against), not a gap.

## What would close it

The closed-channel class first: a row that flips one wall of a
seamless closed spline tube and pins check 6's refusal, then the strip
form read for a loop that winds.

## Closed

2026-12-21, by PR 9729 (`restfront/spline-closed-channel`). Check 6
reads a loop set that winds one closed channel of a chart open across
the other by the strip form (`spline_trim::chart_side`,
`strip_channel`, `geom_brep::props::strip_area`, now shared with the
cylinder and torus arms). Pinned by
`a_seamless_spline_tube_reads_its_sense` (u-round and v-round walls,
f64 and Interval: the flipped wall refuses `CurvedSenseInverted`). The
class was latent: check 7 refuses every seamless spline tube today
(`RingOnCurvedFace`), and the honest-tube row goes red when QUAD's
`a-ringed-spline-face-has-no-volume-lane` lands. Residue, each its own
row: charts closed in both channels and windings that do not sum to
zero (`a-wrong-sense-spline-wall-whose-windings-the-strip-form-does-not-read-passes-check-6`);
`Unlifted` (`a-spline-loop-whose-rows-do-not-lift-is-exempt-from-check-6`).
`NoLever` stays BOXFINISH's; `Undecided`/`Thin` are the posture.
