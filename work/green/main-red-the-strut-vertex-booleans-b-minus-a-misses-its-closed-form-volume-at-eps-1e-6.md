---
id: main-red-the-strut-vertex-booleans-b-minus-a-misses-its-closed-form-volume-at-eps-1e-6
kind: issue
title: "Main red (slow set, ε 1e-6): the strut-vertex boolean's B − A at tilt −0.4, offset ±9e-7, reads a volume 8e-7 off its closed form, past its ±3.1e-7 bar"
status: open
opened: 2026-12-16
priority: P2
cost: E
---


## Finding

Found by EMBEDWALK's `curved-remeasure` lane (MEASUREMENT ONLY), which
ran the test for its gate verdicts; this red is not the gate's.

`sweep::all a_split_through_a_wrap_edges_vertex::a_boolean_through_a_strut_vertex_keeps_one_face_where_the_piece_goes_round`
(`crates/sweep/tests/a_split_through_a_wrap_edges_vertex.rs`, the
volume check before `report`, about line 305; the panic is `report`'s
assert at `:316`) fails at `CAD_TOLERANCE_EPS=1e-6`:

```
2 of 400 failed:
phase 2, sweep 6.283185307179586, tilt -0.4, offset 9e-7: B − A: volume 464.5895970800379 ± 0.0000003099360572061255, closed form 464.58959790006605
phase 2, sweep 6.283185307179586, tilt -0.4, offset -9e-7: B − A: volume 464.5894188153236 ± 0.00000030991988985221153, closed form 464.5894179993476
```

Each misses its closed form by about `8.2e-7` against a pad of
`3.1e-7` (plus `1e-9 · closed`). The plane is `0.9ε` off the strut
vertex here, so the pose is in the band.

Seen on the nightly of 2026-12-16 (run 49725999592, job "full suite
(eps 1E-06, slow set included)", head `065417abc3`) and on a hosted
probe off main `3ca3f2c139` (run 49874379425), which carries a
MEASUREMENT ONLY hook that logs the gate's ask and drops its verdict,
so the test reads what main reads. It passes at the default ε and at 1e-12.

Not bisected. Whether the body or the closed form is wrong at an
in-band offset is the question: if the pose's result is only fixed to
within the band, the row may want the band's volume slack rather than
the pad alone.
