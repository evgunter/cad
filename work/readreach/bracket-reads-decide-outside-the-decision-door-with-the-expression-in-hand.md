---
id: bracket-reads-decide-outside-the-decision-door-with-the-expression-in-hand
kind: issue
title: Generic kernel code decides on a value's bracket outside Decide::sign_within with the Sym in hand, so the read door does not reach it
status: closed
opened: 2026-12-06
priority: P1
cost: H
closed: 2026-12-23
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

## Closed (2026-12-23): the door is where every bracket read answers (`readreach/one-view-of-ends`)

No site was edited one by one. At `Sym` a value that moves has one view
of its ends (`Sym::door_ends`, `sym::read::ends`): its own interval met
with its expression's first-order enclosure, computed once per node per
leaf, the enclosure a sign's read starts from too. `Bounds::ends`,
`certified_bracket`, `structure_ends`, `bracket_read`, `is_poison`,
`is_bounded` and `Interval::from_certified` all answer it, so every
site this row lists does.

**Where the door gives no ends**: a value whose expression holds an
opaque node (an iterate) keeps its own interval's, as before. On curved
bodies that is common, and `an-opaque-value-that-encloses-its-real-over-the-box-is-not-told-from-an-iterate`
is its row.

**What the site list needed beyond that.** Some readers were sound only
on the value's own number, because they compare or key by it, and two
reals' equal ends are no one number:

- `pcurve_cache`'s limb-2 memo keyed a round by its operands' ends. Two
  charts with equal ends and different expressions shared one round. The
  key now also holds what the round computes with (`limb2_memo::derived`,
  the grid); `operands_with_equal_ends_and_other_expressions_share_no_round`
  is red without it.
- `chart_region`'s `exact_pair` and `exact_zero` read exact-bit identity:
  they read `SpanLocate::point_value`, the build's own number.
- `editor-core`'s `exactly_zero` already did.
- `extent.rs`'s `same_point`, `reach.rs`'s `same_frame`,
  `spline_trim.rs`'s `close_gap` and `props.rs`'s `vertex_rings` ask
  `Real::same_number`, which at `Sym` answers by the expression.

**What moved.** The tilted cut certifies whole at ±0.05, ±0.1 and ±0.2
(0 of 1, 0 of 2 and 3 of 5 leaves before): the refused leaves were
`Parted` at the glue query, whose boxes were wider than the points'
spread. Members across every certified leaf build the witness's part.
At ±0.4 and 48 leaves, 33 certify where 29 did, and 0.9995 of the box
where 0.374 did. These were read before main's PR 9799 was merged in:
with it the cut certifies no leaf, whatever its ends are, until
`main-red-a-near-surface-search-leaves-its-probes-on-the-log-so-the-tilted-cut-certifies-nothing`
closes.
The tour's first drive, the plates, the annuli, the segment boss, the
tab, the pad, the bracket and the link keep their verdicts.

**Cost**, three runs each on one process: the tour's first drive 500 ms a
replay before and 497 after; a 16-hole plate 7.1 s and 7.4 s.
