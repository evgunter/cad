# Tiny corner balls and pinched walls

Measurement only, on `embedgate/merge-main-3` `afca119b75`. `trace-and-switches.patch` applies there with `git apply`. It holds the landing census's refusal trace, ported, a small test target (`cargo test -p sweep --test probe_small`) and these switches, read from the environment:

- `PROTO=visits`: a vertex shared alone that a face passes more than once is read one corner a visit, arcs and cylinders included. Not reviewed; no must-refuse row was run with it.
- `PDEPTH=<n>`: the at-rest gate's `max_cell_depth`.
- `FINE=<n>`: an emulation of PR 10274's rule, n splits a question of a cell at the floor and over 16e-9 m wide. Right at eps 1e-9 only, and not that PR's code.
- `CAD_GATE_LOG=<file>`, `CAD_GATE_PASS=1`: log each refusal; let the body finish. `GDUMP=<dir>`: dump a refused body. `QLOG`, `VLOG`: one line a question, a visit.
- `PROBE_R`, `PROBE_TURN`, `PROBE_SET`: `review_d2_adv_probes::probe_small_balls`, the unit cube with its edges rounded.

`pinchgeo.py <dump> <face> <face>`: the two faces' sectors at (1, 1, 1), from the stored carriers.

## The die: a cell at the floor is 32 ball radii wide

`contact_edge_must_carry::the_contact_recourse_...`: a flat 1 m across against an octant of radius 3e-8, sharing the vertex. In exact terms they meet there alone for every radius, and a plane at 45 degrees parts them. Cause 13 of `fourteen-bodies-refused-where-two-faces-meet-at-one-vertex` (`embedgate/tangent-at-a-vertex`).

| | answer |
|---|---|
| depth 40, 48 | refused |
| depth 56, 64, 90 | the test passes |
| `FINE=2048` | the test passes; 240 fine splits, 3,920 in all |
| eps 1e-6 | passes as it is |
| eps 1e-12, depth 100 | passes |

The unit cube with one corner's three edges rounded at 1e-6 (`review_d2_adv_probes`' refused shape): built straight, refused turned by 0.7 about (1, 1, 1), built turned at depth 44, and with 4 fine splits. At 1e-3 the turned one builds after 52,332 splits and 81 s, near the 65,536 pairs, where the straight one takes 228 splits and 1 s.

## Two bodies the pinch test builds and does not check

At pose (3, 1, 0), planes `3v3` and `20v3` at `11v1` (and `16v1` and `25v1` at `1v1`): two corners 0.6 degrees apart, a circle's tangent and an ellipse's. The quadrants lean a sixteenth, about 3.6 degrees, past each edge (`LEANS`), so they overlap at every depth. With a lean of 1/512 tried first, both embed, and no question of that test refuses (86 asked). Cause 7 of the same diagnosis is the same lean.
