---
id: the-boundary-read-is-quadratic-in-the-triangles-through-one-point-or-line
kind: issue
title: The boundary read's time grows with the square of the triangles through one point or along one line, and its memory along one line, to an out-of-memory kill at the export door
status: open
opened: 2026-12-14
priority: P2
cost: H
---


Found by both reviews of PR 9299 (`mesh::read_bounds`, `crates/mesh/src/bounds/solid.rs`), and measured again on that PR's fix pass.

## What

The read pairs each triangle with every triangle whose box meets its own (`Read::pairs`), so its time grows with the square of the number of triangles through one point (a fan about a pole) or along one line (a book of wedges about one edge). Along one line every triangle also holds a contact with every other (`Read::contacts`), and reads the line's stretches against all of them (`Read::read_line`), so memory grows with that square too. Elsewhere the pairs are about linear in the triangles.

An out-of-memory kill at the export door is not a typed refusal: `stl::write_binary` behind `read_bounds` dies with the process, which the clause's "refuse typed" does not license.

## Measurements

Release builds; one solid each.

| shape | the reviews (frozen head `94984909c1`) | frozen head, measured again | fix-pass head |
|---|---|---|---|
| fan about two poles, 1,000 / 4,000 / 16,000 triangles | 0.20 / 2.8 / 57 s (second review) | 0.13 / 2.1 / 35.5 s | 0.29 / 4.7 / 75.6 s |
| wedges about one edge, 400 / 1,600 / 4,000 triangles | 200 wedges 0.59 s, 1,000 wedges 13.7 s, 4,000 wedges (16,000 triangles) killed at 15 GB (second review) | 0.04 / 0.49 / 3.1 s | 0.09 / 1.16 / 7.2 s |
| disjoint unit cubes in one solid, 4³ / 6³ / 8³ / 11³ | 0.05 / 0.39 / 2.0 / 15.4 s (second review); 512 cubes 0.64 s (first) | 0.03 / 0.31 / 1.58 / 9.98 s | 0.005 / 0.016 / 0.041 / 0.121 s |

The cubes were the class ray walking every live triangle once per class; the fix pass reads an axis ray by box query, and the shape is gone. The fans and books are the pairs and contacts above, and remain. They became about twice as slow in the fix pass: its interval filter is now `interval_transcendentals::DInterval` (one home with `geom_core::Interval`), heavier per operation than the read's own interval was.

The first review measured an ordinary ball (80 to 986,048 triangles) at 5.5–9.2 µs a triangle, about four times `tessellate`, linear; the second a hand sphere linear to 2.56M triangles (22.7 s).

A probe of a ball at δ 1e-6 (about 10M triangles) was killed for memory; the kill was not traced to `tessellate` or to the read.

## What closing it takes

The pairs through one point and the contacts along one line read once per point and once per line, not once per triangle: the stretches of a line are one computation, which every triangle on the line now repeats. A float pre-filter (`geom_core::exact::line_side`'s static bound) ahead of the interval would buy back the constant. Until then a mesh this shape refuses typed past a stated size, or the cost is stated at the door.
