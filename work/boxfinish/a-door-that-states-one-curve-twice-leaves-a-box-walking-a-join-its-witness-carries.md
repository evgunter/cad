---
id: a-door-that-states-one-curve-twice-leaves-a-box-walking-a-join-its-witness-carries
kind: issue
title: A door that states one curve twice leaves a box walking a join that its witness carries by equal numbers
status: closed
opened: 2026-12-25
priority: P1
branch: boxfinish/a-foots-reading-is-recorded-once
closed: 2026-12-26
pr: 11757
---


Two edges on one curve join by the statement that they share
(`geom_brep::StatedCurve`), at every scalar alike. Where a door states the
curve once for each edge, there is nothing to share. At `f64` the join then
compares the numbers (`carried_by_bits`, `crates/topo/src/boolean/edge_join.rs`)
and carries where they are equal. Over a box it cannot, so it walks one edge
onto the other, and its record parts from the witness's there.

**Which doors.** Counted at eps 1e-9 with `carried_by_bits` switched off, over
the fast suites of geom-brep, topo and sweep: the joins that equal numbers carry
and a statement does not. topo has 3, all of them hand-built fixtures. sweep has
66, each traced to the line that states the curve:

| joins | what states the curve twice |
|---|---|
| 22 circles | the Boolean's chord in a plane face reads the section again for each chord (`chord_join::bool_planar_chord_spec`) |
| 17 ellipses, 5 circles | a chord in a curved face crossed once reads its own section (`chord_join::chord_spec` with no reading handed in) |
| 15 circles, 1 line | an axial offset mints each edge's new curve on its own (`offset_axial::mint_carrier`) |
| 6 circles | a blend's contact arcs (`sweep`'s `blend::surgery::attach_contact`) |

**Which a document meets.** Over editor-core's fast suite, 4 joins at `f64` go by
equal numbers: 3 on a blend's contact arcs (`edit_bore_two_rims`), 1 on the
Boolean's chord in a plane face (`coincidence_door`). No document there, and none
of `revalue_corpus` with its slow rows, reaches an edge join's carrier over a box.

No suite of imported bodies was counted. The other offset doors
(`offset_together`, `replace_face`) also move each edge's curve on its own, and
no join in these suites met one.

**Why `carried_by_bits` is still there.** With it off, 3 of the 8 poses of
`crates/sweep/tests/a_rigid_turn_keeps_a_slivers_volume.rs` no longer split at
`f64`. On those slivers the section crosses the wall's seam, so two wall faces
state it, and the walk leaves the join undecided. Every other join walks, and no
other row goes red.

**What to build.** Each door states a curve once:

- the split, by
  `a-split-reads-one-walls-section-once-for-each-face-of-the-wall`, which should
  cure the slivers (inferred: their two arcs each came from a face's own
  reading);
- the Boolean's two section chords, by one reading for the pair of surfaces, as
  its carried chords have (`boolean::section_table`);
- the offset doors and the blend, by one image for each statement that they
  move, as a rigid motion has (`geom_brep::Restated`).

**Done** when `carried_by_bits` is deleted and no pose refuses that built with it.
The eight turned slivers say when that is: all of them split at `f64` without it.

## A document over a box that reaches it (2026-12-25)

Two rods of radius 0.5 and length 2, their axes p = 0.6 apart, p boxed, one 0.3 higher, −, a drive of one leaf at
`Sym<Interval>`, main `dd5bc9d18e` with the prototypes of
`work/boxfinish/a-point-at-twice-an-arcsine-reads-off-its-plane-by-the-square-of-the-box.md`. On main the drive is refused
earlier, on `SectionLimbRead::HullSup`, at every width tried (±1e-9 to ±1e-6). With the prototypes every
reading of the box is decided at ±1e-9, ±1e-7 and ±1e-6, and the leaf parts from its witness here:

| verdict | `f64` | over the box |
|---|---|---|
| 7528 | `WedgeRead::Wedge` | `WedgeRead::Wedge` |
| 7529 | `SessionBoxRead::Reach`, the joined edge's certificate | `CarrierRead::On` |
| 7530 | `SessionBoxRead::StoredReach` | `EdgeJoinRead::FarShortOfATurn` |
| 7531 | | `SessionBoxRead::Reach` |

The choice is `Piece::spans`: `carried_by_bits` answers at `f64` and `runs_on` over the box. From there on
the two records run alike as far as they were compared (eight verdicts). By reading, both join the same two edges; the
joined edge's far parameter is the gone edge's own at `f64`, and its far point's foot over the box. So
this is the one thing between that pair of rods and a certificate at those widths. Which door
states the curve twice there was not traced.

## Closed (2026-12-26)

`carried_by_bits` is deleted. The eight turned slivers split at `f64` without
it, since a plane split now chooses a wall's section once for all its faces. Two
edges stated apart are walked at every scalar, so a box and its witness part
nowhere there. That the pair of rods above now runs alike past verdict 7529 is
expected and not run: it needs the prototypes named there. What still states a
curve twice, and so walks, is in
`a-boolean-reads-a-plane-pairs-section-once-for-each-chord` and
`an-offset-and-a-blend-state-one-curve-once-for-each-edge`.
