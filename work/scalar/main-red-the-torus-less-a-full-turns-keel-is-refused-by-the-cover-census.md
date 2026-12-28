---
id: main-red-the-torus-less-a-full-turns-keel-is-refused-by-the-cover-census
kind: issue
title: Main red: the torus less a full turn's keel is refused, its cover unresolved (sweep slow set)
status: closed
opened: 2026-12-25
closed: 2026-12-26
pr: 11325
priority: P1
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

## Cause and mend

PR 11092's cover count, run and not only read. The keel is a V whose apex only
touches the torus, so the three torus faces still cover all of it (118.435 of
118.435 m²). Their shared rim leads off to the keel's cones, so the region was
counted as bounded, and asked which side of that boundary it lies on. The rim
runs both ways over one curve, so there is nothing between its sides: the
remainder reads zero, which the count took for unresolved, as it takes one in
band.

The region is now the whole torus where its rim itself shows it: every edge that
leads off the region runs, within the band and end to end, along others of them
the other way (`rim_closes`, `crates/topo/src/props.rs`, by the reading that
tier 3 tells a slit by, `census::runs_along_whole`). The sum over the torus is
then the count, for three faces or more: two claim the torus once under either
bit, and stay refused
(`two-torus-faces-that-close-across-a-touching-rim-are-refused`). A zero remainder does not say it, since it is a mean width over
all of the rim: the first form of this mend took it so, and a turned body with
two real holes of half a millimetre passed tier 3. Without such a rim, a
remainder in the band or under it stays unresolved, so a sound body whose torus
faces leave so small a hole is still refused. The vertex on the wrap edge has no
part in it. Rows:
`a_torus_is_claimed_once::a_torus_that_a_keel_touches_from_within_is_claimed_once`
and its neighbours.
