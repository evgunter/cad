---
id: a-lunes-wall-refuses-at-its-tips-at-interval-where-its-pose-rounds
kind: issue
title: A lune's curved wall refuses CollapsedChart at its tip at Interval in three of five poses, where f64 holds it
status: open
opened: 2026-12-25
---

`sweep::all a_wall_against_itself_at_its_collapsed_side::a_lunes_wall_is_embedded_at_its_collapsed_sides_at_interval` (`crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs`), first asked when a loft with an arc in it builds at `Interval`. Pinned red at every ε; seen at the default ε, local, 2026-12-25.

The lune is a disc segment on the chord (−1, 0)–(1, 0) lofted to its image turned 0.8 about the chord. Its one curved wall collapses at both ends of its `u`. As built and moved a hundred units out it is embedded. Turned about a generic axis, moved to non-dyadic coordinates, and mirrored, it is

    Refused(CollapsedChart { face: FaceKey(3v1), side: First, vertex: VertexKey(2v1) })

At `f64` all five poses are embedded. The same three poses refuse for the pinned corner at `Interval`, on another arm (`the-departure-arm-refuses-a-pinned-corners-pole-pair-at-interval-where-f64-holds-it`), so the two may have one cause: a pose whose arithmetic rounds makes the side's one point a box. That is a guess; it was not traced.

Done when the lune is embedded in all five poses at `Interval` and the pin is out.
