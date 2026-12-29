---
id: each-face-of-a-pair-concedes-the-shared-cells-error-for-itself
kind: issue
title: Each face of a pair concedes the shared vertex's or edge's error for itself, where the text holds it once
status: open
opened: 2026-12-24
priority: P2
---


## Finding

`crates/topo/README.md` ("A side is read at the order of contact") holds "the error of the shared vertex or edge itself" within ε, separately from the depth. It is one error, held once for the pair. These readings in `crates/topo/src/injective.rs` count it for each face:

| Reading | The two distances | At one point? |
|---|---|---|
| A plane through a vertex (`sign_on`, at a corner) | Each face's corner, as presented, off the plane | Yes, at the vertex. The module doc also lists up to three residuals beside one corner (`work/embed/the-two-edge-frame-concedes-an-unstated-sliver-past-its-second-rim.md`) |
| A plane that holds a shared edge only to the band (`Banded`) | Each face's side on that edge, off the plane | Yes. Off the plane the two are one sum (below, "Two dips past one line"). Off a graph over the same edge neither is read, since a side that is the edge is zero by membership: two spline walls 0.95 ε each past a straight edge of two control points are certified (merge 6's review), and 0.6 ε each are refused by the plane alone (`presentation_rows::second_axis_rows::a_straight_spline_edge_parts_two_tangent_faces_by_one_distance`) |
| The tie's plane (`sides_parted`), along the parting | Each tied side's own gap from the shared vertex, along the parting: `Presented::place` and `Trig::place` admit each within ε of the vertex, and nothing reads how far the two lie past each other | Yes. Both faces on one side of the plane, their sides at +0.95 ε and −0.95 ε along the parting and none off the plane, leaning 0 and 0.01, are read apart at three ε and cross 1.85 ε deep (found by the review of PR 10578, by an oracle) |

What limits it is that the two faces' readings are mostly images of one stored point or edge, so they repeat one error and do not oppose each other. What lets the faces overlap is only the distance between the two images.

Read off the code, and not measured, but for one pair.

**A corner cut in two is a third**, planted by PR 12093's review. A plane face's straight corner of a line and an arc, against a wall over the line's side: the line starts 0.9 ε inside the arc's start and 0.4 ε below it, and the wall stands 0.95 ε in from the line. The pair is certified, either face first, at ε 1e-9 and 1e-6, and the arc's end stands 1.85 ε past the wall's carrier. The line's half is read off the carrier from its own start (`one_epsilon`), the arc's half is parted by a plane that concedes its own corner ε, and the two starts are one vertex only within ε of each other. It was so before that PR.

## Measured

On the gate at 71ef6e7f8d (2026-12-24), over every pair the plane separators part (`read_apart`), the offsets of the two faces' zeros off the separator, read by value. The spread is how far the lower face's zero may lie past the upper one's, which is what lets the faces overlap.

| ε | Fast sets of topo and sweep | Largest spread where a zero is read by value (a corner, or a side on a banded edge) | Pairs past ε |
|---|---|---|---|
| 1e-9 | 9,187 | 0.992 ε | none |
| 1e-6 | 9,187 | 0.707 ε | none |
| 1e-12 | 9,187 | 0.900 ε | none |
| 1e-9 | 1,133 slow tests, picked by name | 0.636 ε | none |

So holding the two as one spread within ε changes no pair and no body there.

**Taken as the distance between the two corners in space**, and not across the separator, three tests pass ε. `near_tangent_pierce_poses::the_band_edge_runs_escalate_on_the_measured_value` and `…::a_section_edge_read_in_band_of_its_face_refuses_typed` stand at 1.0000006 ε, being posed at the band's edge, and the row `cut_corner_rows::a_corner_slid_and_lifted_each_within_eps_is_parted` at 1.08 ε on purpose. A distance would refuse all three, and the spread refuses none. (A fourth test, `two_lumps_touching_from_inside_a_slit_past_its_end_build_in_every_op`, holds a pair read at two different vertices, so its distance says nothing.)

**A side on a shared edge is not read by value**: it is zero because the plane is built through that edge (`On::holds`). Its value was read here all the same. It passes ε in four fast tests at 1e-12, in enclosures widened by coordinates far from the origin, and in one slow test at 1e-9, where the side's line is read on past the edge's end (0.9 ε at the end itself). So the one spread has to be asked of the zeros that are read by value, and not of these.

## Two dips past one line

A face whose corner goes on from the shared line along an edge at a straight angle may dip over that line before the edge bends back. The reading conceded each face's dip within ε for itself, so two dips of 0.9 ε, one from either side, were read apart with 1.8 ε of overlap.

**Decided** (2026-12-28, by the program's orchestrator): what a pair concedes at an edge is one distance, within ε. A dip goes in the one sum, and not in a second bound beside it.

- `Presented::dip` holds how far a presented face runs past its own side. It is measured away from the face, so two faces' dips always run toward each other and are added. A face that withdraws, or whose edge leaves at first order, dips nothing.
- `read_apart` holds the two dips and the overlap of the two sides, each side off the separator by its value, within ε as one sum. A side that is zero by construction counts nothing, and a gap between the sides is taken from the dips.
- The tie's plane (`sides_parted`), the carrier arm (`wall_row` too), the readings tangent at a vertex, the contact's depth (`beside_contact_and`) and the quadric between two splines each add the dips to what they concede already.
- Rows: `injective/pair_rows.rs`, and `two_corners_that_dip_past_their_shared_line_are_not_parted`.

This holds the first two lines of the table above as one spread, where both sides are read by value.

## What is left

- The tie's plane, along the parting (the table's last line): each side's gap from the shared vertex along the parting is still held for itself.
- Two contacts read at second order: each face's depth is held within ε for itself, unless one of them dips.
- The fold conceded beside a collapsed side (`conceded_at_collapse`) is in no sum.
- The dips are added as though both were deepest at one place along the line, which nothing reads. That can only refuse more.
