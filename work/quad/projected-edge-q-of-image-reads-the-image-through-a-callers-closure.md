---
id: projected-edge-q-of-image-reads-the-image-through-a-callers-closure
kind: issue
title: ProjectedEdgeQ::of_image reads a projected image's held fields into a certified quadrature term through a caller's closure
status: open
opened: 2026-12-20
priority: P2
cost: M
---

Found by `boxfinish/knots-weights-seal`'s `Fn(T) -> U` sweep (PR 9692), and raised by its review (m3).

`geom_brep::props::quad::ProjectedEdgeQ::of_image` (`crates/geom-brep/src/props/quad/projected_edge.rs`, `of_image`) is public. Its last parameter is `iv: impl Fn(T) -> Interval`. Through it, the door reads the projected image's held fields (the chart's `major`, the deck's `v_sign` and `v_off`, the image's vectors through `vec`) into the term it certifies. Nothing ties `iv` to the scalar's enclosure. A caller who passes `|_| Interval::from_f64(0.0)`, or any map that narrows, gets a quadrature term built on numbers the image does not hold, and the term reads as certified.

Its callers today:

- `topo::props::quad_lane` (`rotational_face_q`'s edge loop), which passes its lane's read;
- `geom_brep::props::quad::rotational::swap_rows` (sphere, torus), test rows.

Each passes the scalar's certified bracket. The door does not require that.

The other inputs of the term (the interval ends, `ends`, `env`) are also caller-stated `Interval`s. That is why the sweep first set this down as "one more stated input". The difference is that `iv` reads held geometry. The other inputs are numbers the lane computed.

What would close it: the door reads the image by a sealed read. `geom_core::scalar_map::Reads::read_brackets` is the shipped one; a `CertifiedEnclosure` bound gives `bracket_read`. The closure parameter goes, and the lane's call drops its `iv`.
