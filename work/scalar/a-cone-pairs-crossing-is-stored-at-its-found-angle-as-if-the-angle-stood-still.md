---
id: a-cone-pairs-crossing-is-stored-at-its-found-angle-as-if-the-angle-stood-still
kind: issue
title: A cone pair's crossing is stored at its found angle with that angle's motion left out, though the crossing has a closed form in the two surfaces
status: closed
opened: 2026-12-24
parent: from-computed-claims-a-zero-tangent-at-a-dual
priority: P2
cost: M
closed: 2026-12-25
pr: 11072
---


Found by `scalar/a-place-enters-as-a-place-2`, reading `crates/geom-brep/src/pair_section/ruling.rs` `Cell::new`.

`RuledCone::crossing(phi)` reads the ruling at `Cell::at(phi)`, where `phi: f64` is the angle at which the sweep isolated the discriminant's double root. The crossing's point, normal and two lines are formed there at `T`. The surfaces' tangents are carried and the angle's is zero, so at a dual the point moves as if its ruling stood still on the cone.

**It is stored.** `Nodes::read` (`pair_section/cones.rs`) makes it a `SectionNode<T>`. `topo`'s `mint_node` (`boolean/vtxfac.rs`, `let point = node.point`) mints the node's ring vertices there, and `node_near` (`offset_derive.rs`) returns the point to an offset. The other readers found decide (`node_side`, `placed`, `nodes_clear`, `wall_sense`, `read_site`) or name a ray.

**No dual stores it today.** Run on 2026-12-24: the cone and the rod of `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs`, tangent at `(0.5, 1, 0)`, the rod turned in the tangent plane by 0 and by 0.6, each in union, intersection and subtraction. At `f64` all six build and store a vertex at the node. At `Dual64`, with the rod turning about the cone's axis, all six refuse: `GermSectionUnbuilt { why: Carry(NoLane { scalar: "dual" }) }`, since the arcs through a crossing need the march, which a dual does not have. So a stackup over such a body gets a refusal by name and no number. The other storing reader, `node_near`, needs no march, but it reads a body that already has such a node, and the boolean builds none at a dual (by reading; not run).

P2 for that reason: no wrong number can be reported now. Whatever gives a dual these arcs makes this a wrong derivative with nothing to catch it, so that unit waits on this row.

**The angle has a closed form, so no door is needed.** At a crossing the two surfaces share a tangent plane. Its unit normal `n` meets two linear conditions, one from each surface:

- the cone: `n·a = −sin α`, `a` its axis and `α` its half-angle (`n` outward);
- a cone or cylinder partner: `n·b = ∓sin β`, `b` its axis, `β = 0` for a cylinder;
- a sphere partner: `n·(c − apex) = ∓R`, since the plane passes through the apex.

For a cone or cylinder partner `n = p·a + q·b ± r·(a × b)`: `p` and `q` solve the two conditions and `r` is a square root from `|n| = 1`. For a sphere `n` lies in the plane of `a` and `c − apex`, so `r = 0` and `n = p·a + q·(c − apex)`. The ruling is `a − n(n·a)`, and the point is where the two rulings meet (a cone or a cylinder) or `c ± R·n` (a sphere). The found angle only chooses the signs, a selection. The two axes' plane alone does not fix the angle.

Checked numerically outside the tree, on about 19 000 random tangent pairs of each kind at sizes of order 1, near-degenerate ones left out: the point comes back within 5e-13 of the point the pair was built on.

**To settle in the unit:**

- *Two cones whose axes are nearly parallel* lose digits: `p` and `q` divide by `|a × b|²`. Measured outside the tree, 4 000 random pairs of equal half-angles at each axis angle `θ`, in `f64` at sizes of order 1: the point's error is about `4e-16/θ²` at the median and a hundred times that at worst, so 4e-12 at `θ = 1e-2` and 4e-8 at `1e-4`. Exactly parallel axes have no crossing (the two rulings in a shared tangent plane are then one direction), and a cone and a cylinder share a tangent plane only where their axes are at least `α` apart. So the unit needs a form that keeps its digits near parallel, or a refusal there; how accurate the found angle is there was not measured.
- *The conditions are one more than needed.* They agree on a tangent pair and not on one tangent within the band, so which two are used moves the stored point within the band. At a dual it also chooses the tangent for a seed that breaks the tangency, where the node does not persist.
- *It moves `f64` values*, since the point is formed another way, so goldens on cone-pair nodes are re-read.

Cost M.

## Measured by the unit, and what it corrects above (2026-12-25)

**Another pair of conditions, better than the two normal conditions.** The shared tangent plane holds a direction `w` that the partner states: a cylinder's axis, or the line through two cones' apexes. `n·w = 0` with the cone's own `n·a = −sin α` gives the ruling, and the point is the double root of the partner's form along it (`RuledCone::crossing_azimuth` and `RuledCone::crossing`, `crates/geom-brep/src/pair_section/ruling.rs`). `w` stands `α` or more off the cone's axis, so nothing divides by the angle between the axes.

- *Near parallel*, "a form that keeps its digits, or a refusal" is neither what was found nor what is owed. The point's error still grows as the inverse square of `ω`, the angle between the two rulings. It slides the point along both surfaces and moves it off neither (1.5e-15 of the size at most), so no refusal is owed. The review measured it on 4 000 random pairs at each `ω` from 1e-1 to 1e-4, half-angles 0.1 to 1.4, size 1 (`briefs/reports/review-pr-11072.md` on `scalar/briefs`): times `ω²`, the double root on the closed form's ruling is off by 3.3e-16 at the median and 4e-15 at worst.
- *The found angle's accuracy there* cannot be read: the sweep refuses every pair near parallel before it has an angle (`work/sectcone/a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band.md`). Where it answers, the point main stored at that angle stood off the point the pair was built on by up to 9e-7 of the size at ε 1e-6, 4.5e-7 at 1e-9 and 1.6e-10 at 1.37e-12, over the review's random tangent poses.
- *Off tangency, within the band*, the point stays on the ruled cone and misses the partner by the gap between them. Against a cylinder it is the ruling whose distance from the axis is critical, tangent or not.
- *A sphere partner* never reaches the closed form: its tangencies are decided at the pose, and a crossing one refuses there.
- *The found angle picks one of two signs*, decided (`ruling_crossing_ruling`, now `ruling_tangency_ruling`). The two rulings meet where `w` is itself a ruling: a cylinder's axis parallel to one, or a partner's apex on the ruled cone. Walked toward both, at half-angles 0.05, π/4 and 1.4 of the first cone, 1 104 readings at each of ε 1e-6, 1e-9 and 1.37e-12 (the least): main and the unit answer alike and the pick never refuses, since an older reading refuses first. The least sine it was asked on is 0.0098, some 5 cm at the poses' lever, against a band of 1e-5 m at the widest ε.
- *What the pick says when it refuses* does not fit it. `SectionError::Unordered` tells the user that a crossing cannot be placed "on either side of the line" and to move a surface clear of that line, where what is unclear is which of two rulings was found. No sentence that exists fits better (`Pinched` speaks of a count of components). No pose tried reaches it.

## Closed by PR 11072 (2026-12-25)

The crossing's point is the double root of the partner's form along the ruling
that the two surfaces fix in closed form (`RuledCone::crossing`,
`crates/geom-brep/src/pair_section/ruling.rs`), so it moves with both. The
found angle only picks one of two rulings (`RulingRead::CrossingRuling`).

What the ruling sweep hands out elsewhere is
[the-ruling-sweep-reads-its-cells-at-t-and-hands-out-selections-as-t-points](the-ruling-sweep-reads-its-cells-at-t-and-hands-out-selections-as-t-points.md).
