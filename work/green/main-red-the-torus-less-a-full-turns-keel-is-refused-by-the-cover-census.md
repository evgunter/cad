---
id: main-red-the-torus-less-a-full-turns-keel-is-refused-by-the-cover-census
kind: issue
title: Main red: the torus less a full turn's keel is refused, its cover unresolved (sweep slow set)
status: open
opened: 2026-12-25
priority: P2
cost: M
---

`sweep::all a_closed_rider_lying_in_a_face::a_rim_whose_vertex_lies_on_a_wrap_edge_divides_its_face`
(slow set) is red on main at `419a6238219`, ε 1e-9, dev profile, about 2 s
alone:

`crates/sweep/tests/a_closed_rider_lying_in_a_face.rs:107`: "the torus less
the full turn: Err(ResultInvalid { findings: NotFinished { findings:
[SeamRegionCoverUnresolved { face: FaceKey(3v1) }] } }), not a body".

The body is a torus of radii 3 and 1 less a triangular keel turned all the way
round, which touches the torus's wrap edge at one vertex. The tube less its
keel, which the row asks first, builds. A sound body is refused, so nothing
wrong is built.

It passed at `17ad90b13e`, PR 10193's code with main `909847287b` merged in,
at the default ε, 1e-6 and 1.37e-12. So it broke on 2026-12-25, between that
and `419a6238219`. **Not bisected.** Read, not run: of the merges between
them, PR 11092 (check 6 reads every curved face's side) and PR 11121 (the
rest of a torus is no chart region) change that reading.

Seen by the sphere lane of NEARPOINT, whose fix is not in it: the row fails
alike on main's commit alone.
