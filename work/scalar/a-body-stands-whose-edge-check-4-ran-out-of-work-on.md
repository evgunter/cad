---
id: a-body-stands-whose-edge-check-4-ran-out-of-work-on
kind: issue
title: A body stands whose edge check 4 ran out of work on, and the check says nothing
status: dispatched
opened: 2026-12-24
priority: P0
cost: M
---

## What

The contact reader's cover of an edge halves a piece it cannot decide `DEPTH`
(10) times, within `READS` (512) pieces (`crates/geom-brep/src/contact.rs`). A
piece still undecided there leaves the edge at `WedgeRung::Span`, and check 4
(`crates/topo/src/validate.rs`, `wedge_reading`) leaves such an edge unmarked and
raises nothing. So the body stands, and a larger bound can turn that answer into
a refusal, which `docs/DESIGN.md` `[failure]` ("A cap decides whether there is an
answer, never which") rules out.

**Seen by scaling the bound.** The loft of
`a_tilted_d_with_a_crease_hidden_between_stations_refuses_that_edge_mixed`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs`) refuses
`MixedDihedral` with `DEPTH` at 10 and at 5, and builds at 2.

The mark is stored too: unmarked, where more work may read a crease.
`SPAN_HALVINGS` and `SPAN_STATIONS` (`crates/geom-brep/src/edge_wedge.rs`) reach
the same arm, by reading alone. So does `PAIRINGS`
(`crates/geom-brep/src/contact.rs`): past it the cut escalates as
`ContactRead::RowPairings`, which `contact_class` puts at `WedgeRung::Span`.

So do `QUOTIENT_WORK_MAX` (`crates/geom-brep/src/patch_bound.rs`), where a spline
wall's normal turn is not bounded, and `WINDOW_COPIES` (`chart_cover.rs`), by
reading alone. **`QUOTIENT_WORK_MAX` was seen by running**, at `0d2888ab584`: a
flat unit-square floor, exact at every degree, beside a cylinder of radius 10,
with the walk of
`a_spline_faces_agreeing_stations_certify_a_class_only_under_its_bound`. It is the
first input on which more *work* answers there, and the escalation says nothing
of a bound that ran out:

| Floor's degree and `u` spans | At 22 000 | At 40 000 |
|---|---|---|
| (18, 1), 22 spans | crease | crease |
| (19, 1), 21 spans | crease | crease |
| (19, 1), 22 spans | unread, at `Span` | crease |
| (18, 18), 1 span | crease | crease |
| (19, 19), 1 span | unread, at `Span` | crease |

**A limit that is no work did it too, and at a lower degree** (gone: the section
of 2027-01-02): `contact.rs` `Coeffs::times` formed no product past degree 56
(`BINOMIAL_EXACT_MAX`), so a wall of degree 16 along its row on a plane was
unread. The same floor against an upright plane read a crease at degree (1, 14)
and was at `Span` at (1, 16).

## Why P0

**A wrong body stands on it, wrong by far more than ε.** The slab of
`crates/topo/src/turning_wall_rows.rs` has a face folded back over its neighbour
along their flush edge. With its chart cubic along the edge it refuses
`MixedDihedral`. The same surface written at degree 15 along the edge (`ALONG` there
set to 15) is past what `Coeffs::times` multiplies, so the cover decides nothing
(`ContactRead::Crossing`, with no margin), neither the class nor which way the
faces leave the edge is read, and `validate_geometric` answers `Ok(())`. Run at ε 1e-6, 1e-9 and
1.37e-12, each with a dip of 0.02 and of 0.3 (the chart leaves the edge the wrong
way by that slope, and overlaps its neighbour by some 1e-4 and 0.017 of the unit
square's side):

| Degree along the edge | Dip 0.02 | Dip 0.3 |
|---|---|---|
| 3, 8, 13, 14 | refused | refused |
| 15, 16, 18, 20 | `Ok(())` | `Ok(())` |

**No larger bound cures it**: a reader that could not finish refuses as undecided,
and says so. An honest face of degree 15 (the slab unfolded, dip −0.5) is refused by
that too, until the product is formed or bounded another way.

**On a spline edge the limit is lower.** 14 is where the edge is a line. Where it is
a NURBS curve the reader answers up to degree 7 along it and is unread from 8.

**A curved analytic neighbour is not read at all.** A chart flush with a quarter
cylinder along one of its rulings, and folded back over it by a slope of 0.004 at
0.44 of the way along, answers `Ok(())`: an overlap of some 4e-6, 4000 ε at 1e-9. The
honest one ends at `Span` as well. Dips of 0.02 and 0.3 there are refused, by the
edge's stations.

**Fine knots do not hide one fold, and many folds hide each other.** The reader's
first cut is the walls' own knots, so one fold within one of 10, 40, 100, 200, 300 or
400 spans was refused at ε 1e-9. With a fold in every span, quadratic walls end at
`Span` from 40 spans on for some depths, and from 64 for every depth tried.

**A fold too narrow for a halved piece is passed as unread**, at any degree. On a
quadratic chart at ε 1e-6, one 4e-6 deep in slope has an overlap far below ε. At
higher degrees across the edge it does not stay there: on a chart cubic along the
edge, with a dip of 4e-6 at 451/1024 of the way, the overlap is 1.9e-7 at degree 6
across and 9.5e-7 at degree 12, which is 945 ε at 1e-9, and `validate_geometric`
answers `Ok(())` to both.

## The first evidence, which was small

The bodies that the shipped depth passes
and a deeper one refuses lie in a window about 7e-7 m high, 700ε at ε 1e-9.

The loft family of the test above, the tilted D with its arc side down and its
second section 1.2 m along, at angle 0.7 and height 0.64421715: **it builds at
`DEPTH` 10 and refuses `MixedDihedral` at 11**. The height at which it starts to
build, in metres:

| Angle | `DEPTH` 10 | `DEPTH` 11 | `DEPTH` 20, `READS` 200000 | sin(angle) |
|---|---|---|---|---|
| 0.3 | 0.2955195338 | 0.2955197458 | 0.2955202060 | 0.2955202067 |
| 0.5 | 0.4794249256 | 0.4794252689 | 0.4794255380 | 0.4794255386 |
| 0.7 | 0.6442169823 | 0.6442174435 | 0.6442176867 | 0.6442176872 |
| 0.9 | 0.7833261028 | 0.7833266635 | 0.7833269092 | 0.7833269096 |

Below sin(angle) the rulings at the arc's crown turn down, so a body between the
first column and the last is truly mixed, and stands. To run it, on the branch
`scalar/review-a-spent-bound-picks-nothing-r`: `DEPTH_PROBE=11 cargo test -p sweep
--test all probe_depth -- --nocapture`.

`QUOTIENT_WORK_MAX` does not raise the rank: it takes a wall of degree 19 or more,
and no whole body was built that stands on it.

## What `Span` holds

At least three causes, and only the last is a cap's:

- a tangency that no bound can carry;
- a kind with no turn
  (`work/embedsmooth/a-cone-or-spindle-beside-a-spline-face-earns-no-span-bound.md`);
- a cover, or the walk's halving, that spent its work.

**Counted** at main `101e25b51` over the fast sets of `geom-brep`, `topo`, `mesh`
and `sweep` (13115 tests), each reading of check 4's once a test: 40 ended at
`Span`, against some 62000 that read a class or were refused otherwise.

- 25, in 6 tests, after a cover that stopped at `DEPTH` or `READS`: 21 on the
  crossing's margin and 4 on the touch's.
- 15, in 4 tests, for another reason: 10 with no turn bound to carry the crease, 5
  with a row not read as on its plane.

Among the 6 are lofts whose tests hold that they build
(`a_corner_pinned_through_three_sections_builds`,
`a_sweep_turning_about_a_profile_edge_builds_its_wedge`), so a refusal of the
spent cause refuses bodies that stand today. A piece whose arm is not read is
halved to the end as well, so not every one of the 25 is a question that more
work would answer: that is not told apart here. The slow tests were not counted.

**Counted again** at `0d2888ab584` over the fast sets of `geom-brep` (4085 tests)
and `sweep` (3125), every reading and not one a test:

- Check 4 ended at `Span` 13 times in some 247 000 readings, all in 4 tests of
  `sweep`. 11 stopped at `READS`: 4 edges each in
  `a_corner_pinned_through_three_sections_builds` and
  `a_corner_pinned_through_a_cubic_solve_stays_one_point`, and 3 in
  `a_sweep_turning_about_a_profile_edge_builds_its_wedge`. 2 stopped at `DEPTH`,
  one edge read twice in
  `a_pinned_corners_wall_is_embedded_at_interval_as_built_and_far_out`.
- **More work answers none of the 13**: with `DEPTH` 16 and `READS` 40 000 they end
  the same. On these bodies the cause is a margin that is no number (a norm not
  bounded off zero), and not the cap.
- `PAIRINGS` was never passed: `geom-brep` reads 34 open cuts, of 12 pairings at
  most, and `sweep` none. `SPAN_HALVINGS` and `SPAN_STATIONS` were spent in
  `geom-brep`'s own tests alone.

## Where it goes

`work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md` holds
Ev's answer for all of them: an edge that is not read is refused at rest, typed
as a kernel limit. It is parked on the creases that the reader does not read yet.
Landing it closes this row, if the spent cause then says that a cap was reached,
and which. Refusing the spent cause alone could come sooner.

Check 6 had the same shape for a turn it could not read, which PR 10693 makes a
refusal.

## 2026-12-29: what the refusal would cost

Refusing every unread edge at rest was counted on today's main: one tour
scene breaks, and the lofts pinned at a corner. The tables are on
`work/embedsmooth/an-unread-edge-is-left-unmarked-not-refused-at-rest.md`.

## 2027-01-02: measured again, and the degree limit gone

At main `177ebe2a0dc`, `validate_geometric` at ε 1e-9, 1e-6 and 1.37e-12, the same
at each but where the table says. "Scratch" is main with PRs 12340 and 12385
merged, which changes no answer here. The last column is this row's branch.

| Body | Main, and scratch | With the product formed past degree 56 |
|---|---|---|
| The slab's fold along a line, dip 0.02 and 0.3, degrees 3, 8, 14 | `MixedDihedral` | the same |
| The same at degrees 15, 16, 18, 20, 25, 30 | `Ok(())`, edge unmarked | `MixedDihedral` |
| The honest slab (dip −0.5), degrees 15 to 30 | `Ok(())`, edge unmarked | `Ok(())`, edge read as a touch |
| The slab's fold along a NURBS edge of its chart's degree, 8 to 20 | refused, and not for the fold: the area of the flat neighbour is not computed past degree 5 (`VolumeUncomputable`) | `MixedDihedral` |
| A chart beside a quarter cylinder, dip 0.004, degrees 3 and 15 | `Ok(())`, edge unmarked, as the honest one | not touched |
| The same, dips 0.02 and 0.3 | `MixedDihedral`, by the stations | not touched |
| A quadratic chart, a fold in every other span, 50 and 64 spans | `Ok(())` at a dip of 0.001 (from 64 at ε 1e-6), and at 64 of 0.005 | not touched |
| The same, 80 to 200 spans | `Ok(())` up to a dip of 0.02 (not at 0.001, 100 spans and ε 1e-6), and at 200 spans up to 0.3, an overlap of 0.02 | not touched |
| A cubic chart, dip 4e-6 at 451/1024, degree 2, 6 and 12 across | `Ok(())` | not touched |

So neither PR cures any of them. 12340's reader says where a crease changes sign,
and a fold along a flush edge is a touch throughout.

**What still stands by its degree.** A binomial past row 1029 is above the
greatest `f64`, so a product past that degree is poison and the edge is unread,
as before: a wall of degree 258 or more along a line, or 129 along a spline edge.
On a line a crease, a touch and a change of sign were each read through degree
257. No bound on a chart's degree was found in the kernel.
