---
id: bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand
kind: issue
title: Generic kernel code decides on a value's bracket outside Decide::sign_within with the Sym in hand, so the read door does not reach it
status: dispatched
opened: 2026-12-06
priority: P1
cost: H
branch: readreach/one-view-of-ends
---


Found by the reach census (PR 7852). The reach census (`probe/reach-census.md` on `boxfinish/reach-census` at `365a6b5bc8`, 2026-12-06; read or swept, nothing built) holds the site lists with file and line (B-geom, B-topo, B-editor).

About 25 sign reads and the blend's about 40 bracket reads decide on
`lo`, `hi`, `told_reading().ends()` or `upper()` of a value that is
a `Sym<Interval>` over a box, outside `Decide::sign_within`:
`edge_nurbs::free_residual`; `Size::of`, `size::le_zero`,
`HalfAngle::of`; `UnitVec3::measured`, `chord`,
`bracket_within_reach`; `measured_frame`; `square_to_rounding`;
`Along::metres`; `ssi/four.rs`'s `along_side`; limb 2's
`projected::upper`; the blend's `sure` and `sure_below` (and
`battery.rs` storing `aligned` from `hi() < 0`);
`fillet_select::nearest_joint`; `arc_fillet::map_refusal`;
`transform::map_isometry`; `whole_width_len`; `far_from`;
`face_reading`; `carrier_touch`; `intersection_pieces` ordering by
`lo`; the region lane's arm floors; mate's `on_an_axis`; lever
`upper()` bounds; `value::distinct`'s key; `turn::zero` and
`aligned`; `turn_to`; `coordinates`; `box_atan2`; the slide sign;
`verbs::shell::fold_shell_error_at`'s numbers.

The unit, once the read door exists: each site reads through the door
or says why its bracket read is not a decision (a refusal's reported
number, an ordering that cannot change an answer). The gate
(`nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door`)
is pinned at this list and shrinks with it. Whether this is site work
or the door made mandatory for every bracket read is the census's
open question, answered when the door's shape is in.

Signed: (BOXFINISH orchestrator)

## M29's count of bracket reads (2026-12-06)

`probe/briefs/M29-report.md` on `boxfinish/briefs`, addendum 3: reads of a `Sym` value's bracket (`lo`, `hi`, `certified_bracket`, `is_bounded`, `is_poison`, `told`, and the lifts) per leaf.

- Tour: a median of 262 reads over 90 distinct nodes (5.2 reads a node). Corpus: median 9, mean 1,577, at most 187,588 reads over 13,801 nodes (10.6 a node). Tilted cut: a median of 74,082 reads over 7,491 nodes (9.5 a node).
- So an enclosure remembered per node per leaf answers 5 to 11 reads for each one it computes.
- **Who reads** (corpus, of 56.0 M): `within_band` 12.4 M, `pcurve_cache` 9.8 M, `real.rs`'s generic defaults 8.8 M, `carrier_net` 8.1 M, the linear algebra's vectors 6.7 M, `edge_nurbs` 6.0 M. Pruning readers (`bvh`, `topo::boxes`, separation) are 9,912, under 0.02 %: the load is the incidence lanes and the linear algebra under them, not the box tree.
- By kind: `is_poison` 12.9 M, `certified_bracket` 11.0 M, `lo` and `hi` 7.6 M each, `is_bounded` 7.2 M, lifts 6.7 M, `told` 3.1 M.

- 2026-12-20 — moved from BOXFINISH to READREACH by the track split (BOXFINISH log, 2026-12-20).
- 2026-12-21 — **One instance closed: check 7's lift** (BOXFINISH,
  PR 9719). Check 7 re-derived a box scalar's volume through
  `QuadLane::lift`: `Interval::from_certified` of each coordinate's value
  channel, with the expression in hand dropped, deciding the sign outside
  the read door. At an enclosing scalar it now reads the walk's own sum
  through the scalar's sign read (`topo::props::volume_sign`), so the
  sign no longer passes through the lift there. The lift itself remains
  at `Sym<Interval>`: the quadrature lane lifts the point a face is read
  about and the face's geometry (`round_hook`, `lifted_closed_form`,
  `region_carries`), and the value channel is all it reads. At a scalar
  that rounds the re-derivation lifts too, where it embeds one stored
  body exactly.
  The closed gate row
  `work/boxfinish/nothing-stops-a-new-reader-from-consulting-a-box-values-bracket-outside-the-read-door.md`
  did not catch `QuadLane::lift` at a box value. Either its reach or its
  exemption list is wider than its title says. (boxfinish/plate-past-the-junction lane)
