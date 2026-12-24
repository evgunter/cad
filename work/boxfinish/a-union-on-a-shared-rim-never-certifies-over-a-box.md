---
id: a-union-on-a-shared-rim-never-certifies-over-a-box
kind: issue
title: No union on a shared rim certifies over a box: a cut at the rim's own seam reads its angle as anywhere in a whole turn, and the cuts have no order
status: open
opened: 2026-12-24
priority: P1
cost: M
---

**Measured**, on main `802d4c8a8a` and on the branch that files this, alike. A rod of
radius 1 and a half ball on its cap, both revolved about one axis, built as a document.
At `f64` the union builds. At `Interval`, at the document's own point, a box of no
width, the union refuses:

> whether a face of each solid ends on one circle is undecided: enclosure
> `[-6.283185307179589, 6.28318530717959]` (`RimWedgeRead::CoverOrder`)

Driven over the rod's length, by widths from `2.5e-10` to `0.2` at the shipped
settings, no leaf certifies and the union is the deciding node of each.

## Why

`crates/topo/src/rim_wedge.rs` `locus_param` gives a point of the rim its angle in
`[0, τ)`: `th − τ·⌊th/τ⌋`. A rim that is an edge has its vertex at its own seam, angle
0. Over an enclosure that angle is a little either side of 0, the floor is `[−1, 0]`,
and the angle comes out as `[0, τ]`. `sort_params` then cannot order it against the
same vertex read from the other face. `reach_as` cuts the rim at every vertex on it, so
every edge that closes on itself brings such a cut.

`locus_param`'s doc says that its readers do not mind which side of the seam a point
lands on. That holds of a value, and not of an enclosure that holds both.

`work/pcert/topo-reads-angles-off-the-geometry-without-a-stated-reference.md` lists
the function, for the rule (C4) that it breaks and not for this effect.
`work/onecopy/rim-wedge-reduces-angles-by-a-floor-of-the-value.md` is about the floors
themselves, `Touch::holds` among them. Another reduction alone does not cure this: a vertex at
angle 0 is on the cut of the arctangent and on the window's end at once.

That stop is gone (`boxfinish/a-rims-cuts-have-an-order`): the rim is read round from
one of its cuts, and two cuts at one place are one before any order is asked. The glue
door reads the rod's rim over a box as at a point
(`a_rims_reading_decides_over_a_box`). The union does not certify yet.

## What stands behind it

**Measured** at `Interval`, the rod's length in a box from no width to `1e-10`, with the
half ball and with a bell on its cap, in both orders. Each stop is a reading that a value
decides and an enclosure about zero does not.

- **The half ball**, `CurvedPierceUnsupported`. `touch_inside`
  (`crates/topo/src/boolean/reduce.rs`) asked whether a stretch holds an end that is the
  stretch's own bound (`TouchInStretch`), where the answer could not count. It asks only
  where it can. **Gone with the unit above.**
- **The bell**, `JunctionEndUnread` (`Closed`). `junction_window` picks which end of an
  edge is at the junction by which is nearer (`JunctionWhich`). The edge is the rim, closed,
  with both ends there. **At `f64` a rounding of `2.4e-16` picks the start**, and the arm
  written for a closed edge is not reached.
- **Both**, `LineMaterialUnread` (`Unplaced`): a weight that is an enclosure about zero has
  no spread. That is
  `a-weight-of-exactly-zero-keeps-its-spread-at-f64-and-has-none-over-a-box`, which this
  document drives.

PR 10819 cures the last two. **With it merged in, all four unions build** at `Interval`,
in a box of no width. A leaf of a driven document has not been tried.

## What a union that builds still leaves open

**Measured** on that merge, the readings each union leaves open in the box and not at
`f64`, alike in both orders. None is a reading of the rim (`RimWedgeRead`). Whether each is
superseded by an answer, or left live for the drive to split on, is not traced.

| | the half ball | the bell |
|---|---|---|
| `StretchReadingRead::Order` (`crates/topo/src/boolean/stretch_reading.rs`) | 202 | |
| `StretchRead::Order` (`crates/geom-brep/src/curve_face/stretch.rs`) | 10 | |
| `PairWindowRead::Recedes` (`crates/geom-brep/src/curve_pair/pose/window.rs`) | 4 | |
| `EdgeFacePose::Clearance` | 4 more than the 7 at `f64` | 10 |
| `EndRootRead::Spread` | | 23 |
| `EndRootRead::Run` | | 1 |

## Why no leaf can certify: the union leaves 171 readings open at `f64` too

**Measured** on this row's branch (`boxfinish/a-half-ball-on-a-rod-certifies` at
`492354e044`), the rod with the half ball: 171 escalations live on the bracket at `f64`,
391 at `Interval` in a box of no width. A superseded escalation never reaches the bracket,
so every one counted is live.

**Read**, `crates/editor-core/src/drive.rs` `log_read`: a node's first live escalation
speaks for it, and the leaf splits or is refused. So the readings `f64` leaves open stop a
leaf as well as the box's own, and they are open at every member: the first is
`EdgeFacePose::Clearance` at `-9.99999978e-9`, of a ball that touches the wall. No split
moves it. Not driven.

| Who asks (`crates/topo/src/boolean/`) | `f64` | box |
|---|---|---|
| `curved_face_arm`'s look ahead for an edge that lies on the face: `if let Ok(LiesOn) = wall_crossing(..)`, any refusal thrown away | 50 | 157 |
| the same arm's own reading of the covered edge's crossing (`cross`, `covered_posture`), and `interior` | 32 | 33 |
| `touch_inside`, whether each near stretch is off the face | 19 | 125 |
| `sectors.rs` `departure_code`, how an edge leaves a corner, from `resolve_edge_edge` | 60 | 62 |
| the same from `pair_search` | 4 | 4 |
| `lying_on`, where the face's boundary meets a lying circle | 4 | 8 |
| not placed | 2 | 2 |

All 202 `StretchReadingRead::Order` and 10 `StretchRead::Order` are in the first and third,
half in each. The 4 `Recedes` are `lying_on`'s.

**The cause, by reading:** the ball and the wall touch along the rim, and the glue holds
that. The edge that runs into the rim is still read by the crossing method, which cannot
tell a touch from two crossings within the band. The arm then answers from the cover, and
not from that reading. The answer is right and the attempts stay on the record. That is
ERROR-DESIGN E6, and ATTEMPTS'
`a-caught-logged-undecided-reading-stays-on-the-node-where-its-question-was-answered`.

**Proposed, not built, in this order:**

1. The look ahead asks only what it uses, whether the edge lies on the carrier, off the one
   `cross` that the arm reads again just after. To check: that no trim reading can change
   that answer. It takes out the first row, and one of two identical walks.
2. The covered posture, `touch_inside` and the departure each own their attempts: one
   answer on the record, under one name in both lanes, and an undecided reading live only
   where the arm refuses on it.
3. Count again, and then drive the document.

## Where the work stands (2026-12-24), for whoever goes on

- **PR 10838** (`boxfinish/a-rims-cuts-have-an-order`, at `6b71a57559`) gives the cuts
  their order. It is in review, and frozen until the review is in. For its fix pass:
  - `a_touch_rests_on_no_first_cut`, `the_places_of_a_rims_cuts_rest_on_no_zero` and
    `a_touch_over_an_enclosure_has_its_members_record` draw at a seed that varies and
    assert a floor on what they saw. `docs/prompts/implementer-discipline.md` section 8
    wants two tests of each: the search without the floor, and each kind as a written
    fixture.
  - `touch_of` returns the first face's refusal of a piece before it reads the second. A
    piece one face definitely does not hold is `Off` whatever the other reads: read both.
  - **A new refusal, by reading, not built.** `Places::over` compares two cuts as points.
    Each is on the rim to within the zero, so two at one angle and off it to opposite
    sides stand up to two zeros apart, which is in band. Main compared their angles, and
    read one place. Compare the points of the rim nearest them, there and in
    `Touch::holds` (`AtStop`).
- **PR 10819** (`boxfinish/a-closed-edge-at-a-junction-has-no-which-end`, another lane's)
  cures the two stops above. It calls `rim_wedge::Touch::of` in its old form. The merge
  shows no conflict and does not compile, so whichever lands second mends it.
  `boxfinish/a-half-ball-on-a-rod-certifies` holds both, mended.
- **Next, on that branch:** the half ball's open readings, in the table. Which are live and
  which superseded, and what the first live one asks. A page on the cause and the cure goes
  to the orchestrator before anything is built. The bell's `EndRootRead`, and one of its
  `Clearance` readings, are the closed-edge lane's.
- **To count them:** open a `geom_core::k_stats::Bracket` round `topo::union`, and count
  its `escalations` by `source.predicate`, at `f64` and at `Interval`, on the bodies of
  `a_rims_reading_decides_over_a_box`. Whether a leaf splits on what is left is
  `crates/editor-core/src/drive.rs`'s.
- **Read, not traced:** the `Order` readings are exact comparisons of two parameters, which
  an enclosure of one value cannot tell from itself. `stretch_reading.rs`'s callers
  (`before`, `earlier`, `later`) take an undecided one as "not proved", and go on.

**Closes when** the document above certifies a leaf of positive width.
