---
id: limb-2-logs-other-decisions-at-an-enclosure-scalar-than-at-the-witness
kind: issue
title: Limb 2 logs other decisions at an enclosure scalar than at the f64 witness
status: closed
closed: 2026-12-26
opened: 2026-11-24
priority: P1
cost: M
branch: curve/edge-nurbs
pr: 11569
---

Found by reading, in the sweep PR 7716 ran for checks logged at one
scalar and not another; reproduced on that PR's head by its review's
parity run (below). Filed by BOXFINISH's witness-premises unit and
moved here: `crates/geom-brep/src/edge_nurbs.rs` is ISOTAIL's and
SELECT's ground, and rung 3's certificate of an edge on its carrier is
an at-rest certificate, ISOTAIL's charter, not a selector.

`limb2` (`crates/geom-brep/src/edge_nurbs.rs:2303`) branches on the
scalar's witness kind, and on one arm the two kinds state different
decisions on the log:

- **`Offset::Miss { bound: Ok(_), .. }`.** A point scalar decides
  `ssi_hull_value` (`measured_miss`, `edge_nurbs.rs:2543`) and, when
  that is in the band, `ssi_hull_sup` (`upper_bound`,
  `edge_nurbs.rs:2574`): two decisions. An exact-witness scalar takes
  `limb2_enclosure_as`, which states one (`edge_nurbs.rs:2350`).
- **`Offset::Bound(_)` does not differ.** It is only ever built with
  `floor: 0.0` (`pcurve_cache/projected.rs:2892`–`2895`,
  `:2940`–`:2943`), so `limb2_enclosure_as` names `ssi_hull_sup` there,
  as the point arm does.

Both doors go through `dihedral::decide_reported`
(`crates/geom-brep/src/dihedral.rs:259`), the logged funnel, and the
verdicts are choices.

## Reproduced

An `f64` build and an `Interval` build of one document at one point,
their verdict vectors compared (`editor-core`'s
`certifying_vector`), on PR 7716's head merged with main `3ff862c423`:

| document | first parting, `f64` against `Interval` | `pcurve_projected_lever`, `f64`:`Interval` |
|---|---|---|
| `tube_arc` | row 0, #213: `ssi_hull_sup` (Zero) against `pcurve_projected_lever` (Positive) | 8:12 |
| `hollow_tube_elbow` | row 0, #378: the same pair | 16:24 |
| `cone_on_sphere` | row 3, #135: the same pair | 8:10 |

No other count differs on those three. So what parts them here is the
number of `pcurve_projected_lever` rounds before `ssi_hull_sup`, more
at `Interval` (the class row's trace: the lever decisions run per
round until a read clears, which outward rounding moves; and the
parts are halved on a spread reading that takes "spread" where it is
undecided, `pcurve_cache/projected.rs:3165`–`3204`), not the
`Miss` arm above. No run has shown the `Miss` arm's two-against-one.

Under today's certificate (equal vectors) a leaf of any of these
documents at its own witness cannot certify.

## What would close it

Each of the two, separately: the lever rounds counted alike at both
kinds or taken off the log on a ledger row that argues it; and the
`Miss` arm stating the same decisions at both kinds, with a row that
reaches it. The class is
`the-two-lanes-decision-logs-differ-at-one-point-with-the-build-the-same`
(BOXFINISH).

**M13's population for this pair** (added by BOXFINISH's lane-partings
unit, PR 9112, 2026-12-13). In M13's build-record measurement
(`probe/M13-REPORT.md`, `boxfinish/probe-build-record` at `447298e0b`),
51 of the 2,311 parting builds out of 8,673 part at `ssi_hull_sup`
against `pcurve_projected_lever`. That predates PR 9112's repairs and
was not measured again.

## The lever rounds are off the log, 2026-12-23

From SCALAR's `projected-hull-bounds-are-operands-of-t-arithmetic`. Limb 2
reads each part's bound off its hull, which certifies the lever in
certification arithmetic, and takes no `pcurve_projected_lever` decision
at either scalar kind. What parted the three documents above was the count
of those. `editor-core`'s `a_cones_premises_are_on_both_vectors_as_often`
now holds the whole vectors of a cone beside a block equal. The three
documents were not run again, and check 4 still decides its levers. The
`Miss` arm's two decisions against one are untouched, and are what is left
of this row.

## The `Miss` arm states one decision at both kinds, 2026-12-26

Read again on main `b3ac5053a12`. The premise above no longer holds: since
`d83200f9a98` the two kinds ask one question there, and the same one.

- **What limb 2 asks at a break**: whether the distance measured there
  shows a miss (`SectionLimbRead::HullValue`). The rounds stop on a break
  only where its floor lies past the band's zero (`Hull::past`). So the
  answer is a miss, or a floor in the gap, and never "not shown". The bound
  over the span is not asked, and the arm that asked it is an
  `unreachable!`.
- **A point scalar and an enclosure scalar** each log that one decision,
  with one verdict. `within_band/rows.rs`'s
  `a_measured_miss_states_one_decision_at_both_scalars` reaches the arm at
  `f64` and at `Interval`, past the band and in its gap, and holds the two
  logs equal.
- **The three documents were run again.** `f64`'s and `Interval`'s
  certifying vectors are equal: `tube_arc` (661 decisions), `hollow_tube_elbow`
  (1,329) and `cone_on_sphere` (516). The first two are held equal by
  `editor-core`'s `the_lanes_record_alike_at_the_nominal_interval`. The third
  was compared by a probe that is not kept, and its union refuses at `f64`,
  so its vectors cover what is read up to there.
- **What reaches the arm.** A break there always ends in a refusal at a
  point scalar, so no edge that certifies logs it. Counted over 5,000 of
  `geom-brep`'s, `topo`'s and `sweep`'s rows (the Booleans, cuts, glues,
  tubes, revolves and lofts among them) with a line in the arm: no row that
  builds a body from an operation or a file reaches it. What does is a
  carrier made by hand to miss between the fixed points: one is through the
  Boolean's own reader of a conic on a torus (`topo`'s
  `a_near_miss_on_a_fat_torus_does_not_read_on_it`), in band, at `f64`.
