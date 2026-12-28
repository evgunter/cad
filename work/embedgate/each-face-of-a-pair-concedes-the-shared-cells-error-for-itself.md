---
id: each-face-of-a-pair-concedes-the-shared-cells-error-for-itself
kind: issue
title: Each face of a pair concedes the shared vertex's or edge's error for itself, where the text holds it once
status: closed
opened: 2026-12-24
priority: P2
closed: 2026-12-28
---


## Finding

`crates/topo/README.md` ("A side is read at the order of contact") holds "the error of the shared vertex or edge itself" within ε, separately from the depth. It is one error, held once for the pair. These readings in `crates/topo/src/injective.rs` count it for each face:

| Reading | The two distances | At one point? |
|---|---|---|
| A plane through a vertex (`sign_on`, at a corner) | Each face's corner, as presented, off the plane | Yes, at the vertex. The module doc also lists up to three residuals beside one corner (`work/embed/the-two-edge-frame-concedes-an-unstated-sliver-past-its-second-rim.md`) |
| A plane that holds a shared edge only to the band (`Banded`) | Each face's side on that edge, off the plane | Yes, and the module doc says so: "up to `2·zero` over the sum of the sines" |
| The tie's plane (`sides_parted`), along the parting | Each tied side's own gap from the shared vertex, along the parting: `Presented::place` and `Trig::place` admit each within ε of the vertex, and nothing reads how far the two lie past each other | Yes. Both faces on one side of the plane, their sides at +0.95 ε and −0.95 ε along the parting and none off the plane, leaning 0 and 0.01, are read apart at three ε and cross 1.85 ε deep (found by the review of PR 10578, by an oracle) |

What limits it is that the two faces' readings are mostly images of one stored point or edge, so they repeat one error and do not oppose each other. What lets the faces overlap is only the distance between the two images.

Read off the code, and not measured.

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

## Fixed

2026-12-28. A side on an edge that the plane is built through is read by value after all. The paragraph above held against it that four fast tests and a slow one pass ε so. In the four the enclosure is wide, and what tier 3 recorded of the two sides decides them; and pairs that main parts another way first are not asked.

- **Every zero under a separator is read by its value**, whatever it was taken for zero by, and the spread of the two is held to one ε (`one_spread`). Where the values do not decide, the sum of tier 3's recorded residuals does. This refuses two planes each slipped 0.95 ε off their shared edge into each other, which the separator's membership passed: a wedge of any slope, and a groove's leaning end wall. They are refused at once (`slipped_apart`).
- **At a tied vertex**, how far the two sides miss the vertex toward each other along the parting is added to the two distances already summed (`TiedSide::short`).
- **Beside a tangent contact**, the side's own place off the carrier is added to the depth (`contact_depth`, `corner_depth`).

*Not covered*: a curved edge's graph (`two-faces-off-a-curved-edges-graph-concede-its-error-each`), and a spline wall's own row beside what a corner of the wall concedes at order two (`a-spline-walls-row-and-its-corners-depth-are-conceded-an-epsilon-each`). The cylinder a rim sweeps (`rim_cylinder_read`, on the gate, PR 10468) concedes each rim's place at the vertex for itself, up to 1.98 ε, and is owed this rule when the two branches meet.
