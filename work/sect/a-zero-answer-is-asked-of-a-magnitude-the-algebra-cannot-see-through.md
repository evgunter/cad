---
id: a-zero-answer-is-asked-of-a-magnitude-the-algebra-cannot-see-through
kind: issue
title: Four decisions whose zero answer lets the work go on ask the magnitude of one signed quantity, which the algebra may not prove zero where it proves the quantity so
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by BOXFINISH's lane on
`a-line-and-a-plane-are-asked-at-the-lines-ends-and-nowhere-else`
(2026-12-24), by reading the code. No failing body is known at any of
these sites.

`Sym` can prove a signed quantity `h` zero and not prove `|h|` zero: the
magnitude is a root, and the zero form does not always pass through it.
Over a box the number is then wide and holds zero, so a decision on `h`
answers Zero and the same decision on `|h|` escalates. That lane met it:
with a line's end decided by its distance from the plane, a slab along a
leaning boxed vector refused, which builds with the signed height decided
(`a_leaning_vector_over_a_boxed_rise_on_a_tilted_plane_stores_its_tilt_and_no_more`
in `crates/sweep/tests/a_sweep_keeps_the_frame_it_is_handed.rs`, which
sees it at ε 1e-6 only).

Searched once, `crates/*/src`, for a margin that is `.abs()` of one signed
quantity. These four are at a generic scalar and go on where it reads Zero:

- `crates/geom-brep/src/intersect.rs`, `ConeSphereStation`: a circle's
  height on the cone's axis, Zero at the apex.
- `crates/geom-brep/src/pair_section.rs`, `SiteFootAlong`: the residual
  along the tangent, Zero where the foot is found.
- `crates/topo/src/solid_contain.rs`, `clear_of_carrier` (INSIDE's): a
  point's elevation over a face's plane, Zero where a ray runs in it.
- `crates/sweep/src/revolve/leg.rs`, `Heading::parallel` (LATHE's): the
  sine between two turns' directions, Zero where the path is planar.

The way out is to decide the signed quantity, with either sign read as
"off", and to tell the miss by `MarginDiag::distance` where a distance is
wanted. `SiteFootAlong` first needs `decide_lengthened` to take a signed
margin.

Not of this shape: the sites that need the magnitude to be positive
(a zero refuses there whichever is asked), those that read `f64`, and the
norms of vectors, which have no one sign to ask.

## Two more, with the first body known to fail by them (2026-12-25, cured)

`crates/geom-brep/src/pcurve_cache.rs`, `ChartIncidence::Point` and `ChartIncidence::Line`: the distance of a corner and of
an edge from their planar face, which tier 3's checks 3 and 5 ask (`topo::validate::vertex_on_plane`, `edge_on_plane`). The
body is a slab on a tilted sketch plane, along a vector that leans by half of ε over a boxed rise of 0.95 to 1.05, at ε 1e-6.
Its finish left four corners undecided, each distance in `[0, 0.0106]` or `[0, 0.0036]`, and with those cured it left edges
undecided the same way.

**Measured on the four corners**, each form decided alone: the signed height over the plane as stored reads Zero; its size
does not, and neither does the signed height over the plane slid to the corner, which has a quotient in it.

So over a box the distance is one question behind the reader door: by its number, and where that does not decide, by whether
the signed heights over the stored plane are all `Zero` (`distance_from_plane`). A point scalar's code and record are what
they were, and the box's record holds the same one answer.

Real leans finish, and so does this one at the other two ε. Rises from ±0.1 mm to ±5 cm were refused and ±1 µm was not.

## One more, not cured, with its body (2026-12-26)

`crates/topo/src/ruled_region.rs`, `RuledRegionRead::OnBoundary`: whether a point is on a cylinder's or a cone's face's
boundary, asked of its distance from every edge together. A pin and a ring's bore on one boxed radius (5 mm ± 5 µm), the pin
standing 2 mm out, assembled, and a union of that with a block 5 cm away, at ε 1e-9: the union leaves the question open eight
times, each on `[0, 2.5e-8]`, and no leaf of four certifies. At ± 50 nm nothing is open. The assembly itself leaves nothing
open there.
