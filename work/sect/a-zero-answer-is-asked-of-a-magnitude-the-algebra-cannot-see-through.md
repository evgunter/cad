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
