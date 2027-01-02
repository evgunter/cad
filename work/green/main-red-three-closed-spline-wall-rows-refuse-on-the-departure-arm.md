---
id: main-red-three-closed-spline-wall-rows-refuse-on-the-departure-arm
kind: issue
title: main-red: three slow rows on a closed spline wall refuse Uncertified Departure where they want Embedded
status: closed
opened: 2026-12-29
priority: P1
closed: 2026-12-31
---

Three slow rows of topo's `all` fail at `f64` and ε 1e-9 on main `2929bc5b02`, run there alone, and on
SECTARMS's gate branch the same way:

- `a_face_across_its_walls_seam_is_embedded::a_solid_whose_wall_closes_is_embedded`:
  `Refused(Uncertified { 3v1, 4v1, Edge(4v1), arm: Departure, spent: None })`, "across it";
- `a_face_across_its_walls_seam_is_embedded::the_two_faces_of_one_wall_are_embedded_at_their_generators`:
  the same refusal, U (0.3, 0.95);
- `a_station_is_placed_on_its_own_sheet::a_solid_on_a_wall_that_meets_itself_off_the_face_is_embedded`:
  the same on `Edge(3v1)`.

Each wants `Embedded`. No bisection: the merges into `crates/topo/src/clearance` before that main are
PRs 12045, 12051 and 12120.

`work/embed/a-spline-walls-rest-against-its-cap-refuses-at-the-cutters-floor-at-the-least-eps.md` holds the
first two at an ε under 5e-12, for another refusal (`Floor`).

## Closed (GREEN, lane C, round 18)

Settled on main. All three rows pass on main `d4ab7154519` at 1e-9 (debug, run
together). Not bisected: the merges since `2929bc5b02` that touch
`crates/topo/src/clearance` are EMBEDGATE PRs 12148 and 12179 and ONEROUND PR
11948. Nothing traces to NEARPOINT.
