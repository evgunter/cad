---
id: a-conic-paths-disjoint-meet-falls-back-silently
kind: issue
title: A conic path's met point or tangent falls back to its evaluation where the meet is disjoint, which the same file treats as a fault
status: open
opened: 2026-12-14
priority: P3
cost: S
---


Found by PR 9288's delta re-review (site 10 of
`enclosures-read-a-weaker-bound-where-a-stronger-one-exists`).

## What happens

`crates/geom-brep/src/curve_face/spline_face.rs:371` and `:392` read
`meet3(..).unwrap_or(<the evaluation>)`. `meet3` returns `None` only
where two certified enclosures of one value share no point, "so an
argument behind one of them is wrong" (`krawczyk.rs:95-98`). Elsewhere
the same file treats that as a fault (`Pair::residual`'s caller returns
`SplineFaceRefusal::Fault(..)`, `spline_face.rs:978-982`), and
`surfaces/nurbs.rs` `meet_vec` debug-asserts. Here it silently widens
back to the evaluation: sound, but a broken argument goes unseen. The
reviewer's fuzz (51 000 conics) never reached it.

## Also seen

- The per-axis read at `spline_face.rs:297-314` is a second copy of
  `crates/geom/src/curves/boxes.rs:205-248` (`conic_frame_aabb`): the
  same loop over the unit axes, `height_along`, the extent over an
  `ArcWindow`. They differ on refusal (`is_certified` here, a NaN fold
  there). One home, in `geom`.
- `rows.rs:1222-1321`, `a_conics_path_holds_the_curve_its_stored_numbers_state`:
  its doc says it "reads exactly: the stored numbers' `V`", but the
  lifted path encloses the frame's polar factor's curve
  (`Frame::map_scalar`, `crates/geom/src/frame.rs:268-272`), not the
  stored `u_ref`'s. Over random frames the model misses by 4e-18 to
  1e-17 of the semi-axis (7 of 20.7 M checks; e.g. an arc-held ellipse
  at x = -3.141591765571961). The doc overstates; the design is as
  intended.
