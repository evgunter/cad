---
id: a-pieces-farthest-from-its-own-carrier-is-read-loose-in-the-pieces-length
kind: issue
title: A piece of an edge on the face's own carrier is read far off it, the more the longer the piece, so a set's reach is several times the trim's distance where it is nothing
status: closed
opened: 2026-12-23
closed: 2026-12-24
pr: 10569
priority: P1
cost: M
branch: embed/a-piece-on-its-own-carrier-is-read-in-closed-form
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

**Review tier: single, full, letter M** (EMBED orchestrator, 2026-12-24,
before any draw). **P1**, since the parts it reaches are read at up to 3 s each
and are refused past the budget.

## Built (2026-12-24, `embed/a-piece-on-its-own-carrier-is-read-in-closed-form`)

**One reading, which was there already, and no form for each pair of kinds.**
`geom_brep::edge_operand` decides whether an edge lies within a band of a
carrier over its whole span. An edge certificate takes it of each of its faces,
and a moved body's trim is derived by it. A part is now asked it once, before
it is cut (`part_distance::on_the_carrier`). Where it lies on the carrier, a
set about any piece of it is no thicker than that reading allows
(`geom_brep::distance_within`), however long the piece.

**It is asked at ε, and closer where that set does not clear**
(`part_distance::closeness`): at half of what the trim stands past the band,
which clears a stop read at the band too. Not the closer alone, as first built:
a trim that stands 1e-4 of ε past the band then asked a fitted spline to lie
closer to its carrier than it does, and the spline was cut. It is never asked
wider, though a wider answer would serve parts a little off the carrier: the
reading's closed forms take the band to be small beside the carrier's radii, and
a torus meridian's is a bound only then.

**A set says how thick it is once** (`cell_region::Near`'s `off`, `holding` and
`apart`): its reach follows from the first two, and `near_is_free` reads no
distance again.

**Measured**, f64, opt level 1, main's two readings (before
`embed/a-part-is-read-by-its-feet-once`) beside this in one build:

| | parts | lost | newly cleared | seconds |
|---|---|---|---|---|
| tube circles beside a torus's patch, tube radius 0.02 mm to 50 m, eps 1e-9 and 1e-12 | 208 | 0 | 88 | 91 to 0.33 |
| random arcs beside and over a patch, 1 mm and 1 m | 115 | 0 | 3 | |
| random segments beside a cube's top | 23,326 | 0 | 0 | |
| random arcs and cubics beside a disc's rim | 289 | 0 | 3 | 9.5 to 6.5 |

Each of the 207 circles that clears takes one piece, 8 ms at most. The other's
trim is not past the band, and nothing is asked of its feet. No random part
within the band of a face read clear.

**On everyday bodies** (248 families of booleans, sweeps, lofts, shells and
blends at 20 mm, one pose, the rest ask wired, three at a time, each part read
by main's reading and by this in one run): 6,009 parts, 311 s to 106 s; over
0.3 s, 280 to 21. No answer moved (5,515 clear in both, 494 handed on in both).
Of the 190 families that built, 174 are Embedded; 10 refuse and 1 crosses, and
do so with the ask off too; 5 ran past the 60 s allowed.

**What a failed ask costs.** It is asked with no gap to its band, so a part with
an end, a quarter or its middle off the carrier is told so by that point. On
those bodies 1,995 asks failed and cost 0.30 s together, 4 ms at most, against
1.7 s for the 1,441 that served. A circle made to lie about ε off a torus with
its five points nearer can take up to about a second. On 190 arcs 0.6 to 1.4 ε
off a torus the worst added 0.13 s to a part that takes 0.9 s in any case. No
limit is set.

**What it does not reach**: a part within a band or two of the carrier and not
on it, which is cut as before. Its budget is `FEET_BUDGET`'s, by price. None of
the everyday bodies has a dear one: the parts still over 0.3 s are circles
millimetres off the carrier but at an end, and single points. Where a part is
held in one piece and still takes 0.1 s or more, the time is in placing its
station in the trim (15 of 17 stacks sampled in the reading, on a cross hole),
not in the ask.

Rows, in `feet_rows`: `a_part_on_the_carrier_clears_in_one_piece`, 3 asks of the
face's door where it was 533;
`a_part_on_the_carrier_is_read_as_close_as_its_trim_stands` for the closer ask;
`a_part_near_its_carrier_is_read_whole_beside_a_trim_just_past_the_band` for the
ask at ε; `what_is_held_of_a_part_on_its_carrier_is_no_less_than_it_stands_off`
for the bound itself, over a plane, a cylinder, a sphere and a torus. The rows
that hold the budget took parts on the carrier; they take them half a band off
it now.
