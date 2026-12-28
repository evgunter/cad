A ring whose every corner stands on the line that divides its face is now placed when its outline is made of arcs. A plug with curved sides that touches the sides of the hole it sits in refused `RingHomingAmbiguous`; whether it did followed the order of the join's segments.

## What it is now

The join divides a face along a run and has to say on which side each ring of it lies. Where every site of a ring is on the run, a point inside a segment still to be joined says so. On main only a section of two planes had such a point, its middle.

- **One door for every kind of segment** (`boolean::join`'s `point_to_come`): along an edge of either solid, a point of that edge; on a carried section, a point of the arc between its two sites; of two planes, a point of the chord. It is asked only where nothing else says a ring's side.
- **The point is not the middle.** A segment can touch the run between its ends, and says nothing where it does. A drawn fit is symmetric, so that is its middle: of a round plug drawn in two arcs, each arc's middle touches a side of a square hole. So the point is at 63 hundredths of the span, one of `OFF_THE_MIDDLE`, which this file has for the same reason.
- **The same where a ring's own edges are read** (`ring_edge_points`), after their middles, in the join and in the fate cut, and for a chord that the fate cut has still to draw. The round plug in two arcs needs all of these.

A point that is itself the touch says nothing, the polygon's other segments speak, and where none does the ring refuses as on main. `a_polygon_with_every_site_on_the_run_goes_by_the_middles_of_its_segments` holds that case.

## Why one point speaks for all of a segment

It crosses the run nowhere between its ends. The run's edges are the face's own and the chords already joined. A segment that crossed an edge of the face would have a site there. A chord already joined and this segment lie both in the face and on the other solid's boundary: in two of its faces, they meet on its edge, which is a site; in one, both are arcs of one section, which cross at a node alone, a site too. A touch changes no side.

**The arc is read twice**, here and at its own join, since that join picks the site its curve starts at and the face it is minted in from the body as it is then. It is one arc both times: one component's carrier, the same two sites, and of the two arcs between them the one that the germs name, a sign clear of the band at every member. Both readings go through one door (`carried_arc`, cut out of `carried_chord_spec` unchanged), and `a_point_inside_a_carried_segment_is_on_the_chord_its_join_makes` compares them, from both ends and on both arcs.

**Nothing is taken off the record.** What the point is read by stands on it, at a point as over a box.

## Against main

`arcplug`, the generator that found this, documents 0 to 299 in the join's own order, and 48, 6014 and 6019 in 24 drawn orders each. Main is 68e3d227de6, which this branch has in.

| of main's 31 `RingHomingAmbiguous` (12 documents) | |
|---|---|
| build | 14: L ∪ P and P ∩ L of 48, 64, 124, 132, 136, 139, 276 |
| go to `RingMeetsOuter` | 17: P ∖ L of the same seven; L ∪ P, either way round, of 59, 86, 128, 161, 261 |
| stay | 0 |

L is the frame united with its plug, P the plate.

- Of the other 3,773 operations none is lost and none changed, by faces, records and volume.
- The 14 have the volume that their operands give, counted apart from the result: L lies in P, so the union has P's and the intersection L's. 42 operations that follow them and could not be asked before all build, their volumes consistent.
- **No drawn order changes an answer** of 48, 6014 or 6019. On main 77 do.
- `validate_pseudomanifold` passes the seven unions. On the seven intersections it reads `CensusUndecidable`: it cannot place a plug and a frame that touch, and says so of their lump on main too. It says the same on both sides of every other operation.

A round plug of two to six arcs in a square hole that it touches on all four sides, with a plate below it, through it or flush: 150 operations, each in every turn of the list. In 16 main refuses `RingHomingAmbiguous` in some orders or all. With four arcs, four of them now build in every order and four are `RingMeetsOuter` in every order. With two arcs, eight are `SectionLoopUndecided`, and P ∩ L with the plug standing out, which main refuses with `ClassificationInvariant`, builds. Nothing else changes.

## What is left

- `a-face-between-a-hole-and-a-plug-that-touches-its-sides-is-refused-for-a-ring-that-meets-its-outline` (open, P1) has the 17, by document.
- `a-face-that-touches-the-other-solid-at-every-edges-middle-offers-no-witness` (new, P1): the round plug in two arcs goes past this refusal and stops at `SectionLoopUndecided`. The candidates for a witness inside a face start at the edges' middles too.
- `a-cone-section-off-its-value-has-no-point-to-place-a-ring-by` (new, P2): the one kind of section the door gives no point for. No document drawn reached it.
- `a-polygon-of-curved-segments-with-every-site-on-a-run-is-placed-by-nothing` closes.

## Rows

- `a_plug_of_arcs_in_a_frames_hole_meets_the_plate_in_every_order`: five plugs, flush with the plate, by volume, and one shape in every turn of the join's list, both ways. Red where no arc gives a point, and where the point is the chord's: one plug has two corners on a side of the hole that bends in between them.
- `a_round_plug_that_touches_a_square_hole_meets_the_plate_in_every_order`: four arcs, as high as the frame and standing out of the plate. Without a point on a carried section, 6 of 24 orders of the second refuse; without one on an edge, 6 of 24 of the first. And two arcs, standing out: red where a ring's own edges say its side by their middles alone.
- `a_plug_of_arcs_meets_the_plate_at_an_interval`: the same at an enclosure.
- `a_segment_still_to_be_joined_states_the_middle_of_a_straight_one_alone` is gone with the function it read.

## Verification

On 2798550e8d1 unless said:

- All 87 scripts of `scripts/gates` with `GATE_BASE`, fmt, `scripts/work.py lint`.
- On its last code but one annotation comment: the seven rows of `a_ring_joined_along_its_face_goes_with_its_partner`, each alone, at 1e-9, 1e-6 and 1.37e-12, green; `topo`'s unit rows of `chord_join::`, `boolean::join::`, `boolean::fate::`, `loop_side::` and `splitting::` at the three, green but for one, below; clippy on `topo` with all targets and features; the doc gate's workspace pass.
- The one red: `a_spline_bounded_wall_island_re_homes_its_bystanders_as_the_ball_says` at 1e-6, on a seed it drew. It is on a curved face, with no segment to come, and has its row (`a-spline-bounded-wall-island-refuses-ring-homing-on-two-fuzz-seeds-at-1e-6`). It is red here at 11 of 300 seeds; the same count on main is building, and follows as a comment.
- The mutants named under Rows were run on these poses with a switch in `point_to_come`, before the point went off the middle and the rows were cut to size.
- Not run: the hosted suites.
- The three new rows take 21.9, 8.7 and 1.8 s, in the slow set.
