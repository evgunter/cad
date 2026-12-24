---
id: a-pieces-farthest-from-its-own-carrier-is-read-loose-in-the-pieces-length
kind: issue
title: A piece of an edge on the face's own carrier is read far off it, the more the longer the piece, so a set's reach is several times the trim's distance where it is nothing
status: open
opened: 2026-12-23
priority: P2
cost: M
---

Found while counting the runs of the rest ask's slow rests
(`a-runs-stop-is-covered-again-for-every-set-and-every-piece`). Not built.

**What happens.** A rest read by its feet holds a distance to the whole
trim, `apart`, which is there to spare each stop its own near run
(`clears_every_stop`, `crates/topo/src/cell_region.rs`). It spares one where
`apart` less the set's reach is past the stop's certified error. The reach is
the piece's farthest distance from the carrier
(`piece_farthest_from_carrier`,
`crates/topo/src/clearance/part_distance.rs`), read from above by the mean
value over the stretch, and that reading grows with the piece's length
wherever the edge lies.

**Measured** (f64, ε 1e-9, on `embed/rest-ask-scratch`): in
`a_near_right_angle_drum_pair::the_unions_ask_refuses_where_the_stuck_wall_meets_the_row`
and
`germ_sphere_torus_placements::the_rings_solid_is_embedded_through_its_sections_join`,
the slow rests are circles and splines that lie on the face's own cylinder or
torus, 0 to 4e-12 off it. The reach at the last run of most of them reads
1.5e-8 to 7.4e-8 (1.0e-2 on three), against a trim 1.01e-8 to 1.03e-8 off.
The stops carry an error of 1e-9 and are compared at it. So the reach alone
keeps `apart` from clearing them, and each rest runs to its stops 310 to
1,000 times over its 45 to 95 pieces.

**The lead.** A closed form where the edge lies on the carrier: a circle or an
ellipse that is a section of the cylinder, a circle coaxial with a torus, a
ruling. The distance is then the two carriers' own, whatever the piece's
length, and `apart` clears every stop of a long piece at once. The heads'
surface stratum reads its reach by the same function
(`within_by_surface`).

**What it moves.** The pieces a part is cut into, and a set now undecided may
be decided, so verdicts can move from a refusal to a clear. It is a change of
a reading, with an argument of its own.

**Two turned pipe elbows cost 6 to 7 s by it** (2026-12-24, rests asked,
`embed/a-piece-reads-the-stops-near-it-scratch` at 2fa246868e,
`crates/sweep/examples/pipes.rs`, bodies B and C). Each of their 16 slow rests
is a circle on the other face's torus, whose reach reads 4.8e-8 at 1/32 of the
rest and 4.7e-11 at 1/1024, as the square of the length. The trim reads
1.01856e-8 off, so `by_feet`'s first reading (`StopsBy::PartDistance`) cuts
the whole rest to 1,024 pieces, 0.77 s, one piece under its budget. As built the
faces' boxes part the same rests at once. With the first reading skipped the
second takes 31 to 49 pieces and at most 0.06 s.
