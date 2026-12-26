---
id: a-fitted-cap-cut-by-planes-has-a-sub-range-trim-image
kind: issue
title: A moved fitted cap's plane x fit edges span a sub-range of their sections, which the trimmed lane refuses (QuadratureUnsupported), so its volume is not taken
status: closed
closed: 2026-12-23
opened: 2026-10-09
priority: P0
refs: [a-moved-fitted-faces-corners-have-no-root-on-a-derived-spline-section, a-fitted-face-trimmed-by-a-section-has-no-volume-rule]
cost: M
---

Found by SHELL's fitted-corners unit. `crates/sweep/tests/encl_curved_loft_shell.rs:719`'s
`a_moved_fitted_cap_stands_its_corners_on_the_held_sides` moves the unit
box's cap (a bilinear NURBS patch over `[-1, 3]²` at `z = 1`, wider than
the face) by ±0.05. The move builds, every corner lands on the closed
form `(x, y, 1 + d)`, and tier 3 passes every phase but check 7, which
refuses the cap alone:

`VolumeUncomputable { source: Face { source: QuadratureUnsupported { what:
"a General trim image whose carrier interval is not its own knot domain —
the trimmed lane subdivides the stored image whole, and a sub-range would
integrate along chart the face does not bound" } } }`

(`crates/topo/src/props/quad_lane.rs:814-843`, the trim-piece guard). Each cap
edge is a side plane's section with the fit, whose carrier is the whole
branch across the fit's window; the edge spans the part between its two
corners, so its stored image's carrier interval is a sub-range of the
image's knot domain. The guard's comment said "NO ROW AND NO KNOWN
PRODUCER … nothing at rest stores a sub-range"; the moved fitted cap is
a producer, the row above reaches the guard at ε = 1e-9, and the comment
now names both.

Owed: the trimmed lane integrating a sub-range of a stored image (split
the image at the carrier interval's ends), or the edge storing its image
over its own span. The closed form is waiting for it: the moved box's
volume is `4 (1 + d)`, which the row above can then assert in place of
the refusal. `a-fitted-face-trimmed-by-a-section-has-no-volume-rule` is
the window refusal the same fit reaches when only a side moves.

**A second producer** (SHELL's NURBS × NURBS section unit, 2026-10-10):
the shelled twisted loft, `topo::shell(twisted_loft(0.3), 0.05)` at
`CAD_TOLERANCE_EPS=1e-6`, with its top rims certified (on a scratch
build, `work/isotail/a-moved-lofts-top-rim-refuses-its-at-rest-certificate.md`, since
fixed on main),
builds every edge and corner and stops at tier 3 with this refusal:
`NotValid { VolumeUncomputable { face: FaceKey(9v1), source:
QuadratureUnsupported { "a General trim image whose carrier interval is
not its own knot domain …" } } }`.

**A third producer** (PCERT, PR 4410, 2026-10-12): `Body::split_edge`
now carries a `General` row to each child, as the parent's image over
the child's part of the edge's interval
(`crates/topo/src/pcurves.rs`, `split_cache`). So every split of a seam
holding a `General` row stores this shape. Before 4410 the split left
that face rowless, and the lane refused it too, so this is no
regression. `crates/sweep/tests/split_edge_fitted_rows.rs`'s
`the_mint_rederives_the_carried_rows_and_the_trimmed_lane_refuses_their_sub_range`
is a live witness: the interior-column body's volume is `Ok` before the
split and this refusal, on the widened wall, after it. The fix the
"Owed" paragraph names serves this producer as well.

Moved from QUADTAIL to QUAD on 2026-11-20, by `git mv`, when QUADTAIL merged into QUAD: QUADTAIL held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one QUAD carries.

## 2026-12-13: the witness's edges are the fit's isos now (lane `embedsmooth/native-iso`)

The offset door now states a plane × spline section that is the
spline's own level row as that iso (`replace_face` `derive_edge`, over
`offset_derive::WallSection`). The fitted cap's four edges in
`encl_curved_loft_shell`'s `a_moved_fitted_cap_stands_its_corners_on_the_held_sides`
are the fit's interior rows and columns, so the cap's loop is a
rectangle of coordinate lines: tier 3 passes and the volume holds
`4 (1 + d)` (the row is re-pinned there). A plane × fit edge that is
no row of the fit (a fit whose rows are not level in the plane's
normal) still takes a `General` image over a sub-range, so the lane gap
this row names is untouched, and it is now **unwitnessed**: the
row it cited finishes, and no live row reproduces the refusal. Whether
to close it or find a witness of that shape is QUAD's call.

## One producer gone (PICKUP, 2026-12-15)

Since PR 9132 (`embedsmooth/native-iso`) a moved plane's section with a
fitted cap on a level row of the fit is stated as the fit's iso over the
whole row, so `sweep`'s `shell_general_door` spline-capped box no longer
reaches this guard: the moved box and the sealed shell weigh their
closed forms, and those rows assert them. PR 9132's own body reports
`encl_curved_loft_shell`'s `a_moved_fitted_cap_stands_its_corners…`
finishing at `4(1 + d)` the same way. The other producers named above
(the twisted loft's NURBS × NURBS section, `split_cache`'s carried
`General` rows) are not level rows and are untouched.

## 2026-12-23: what the gap costs a section's chords (SECT)

A chord of a carried section is its component's whole carrier and a span,
but for a chord on a spline wall, which holds the net cut to its span
(`chord_join::cut_arc`), this refusal being one reason. Stored whole there, a
cone across a lofted wall and a lofted cylinder less a ball stopped at it
(three rows of
`a_cone_across_a_lofted_wall_is_joined_on_its_section_value`, one of
`a_lofted_cylinder_less_a_ball_holds_its_volume`). What is left of the
cut is
`work/sect/a-chord-on-a-spline-wall-holds-its-own-cut-net-and-is-proved-again.md`'s.

## Closed

The lane splits a stored image at its edge's ends, in certification
arithmetic, and subdivides the part between
(`geom-brep/src/props/quad/trimmed.rs`, `TrimPiece::over`). The moved
curved cap and the split `General` seam measure
(`encl_curved_loft_shell::a_moved_curved_fitted_cap_builds_where_its_fit_certifies`,
`split_edge_fitted_rows::the_mint_rederives_the_carried_rows_and_the_trimmed_lane_measures_their_sub_range`).
The twisted loft's shell was not run again. A part of an image whose weights
vary still refuses, by name: no mint makes a rational `General` image.

A boolean that cuts a ring's own edge builds by it: the loft prism less a
brick in the middle of its flat wall, less a second across the first
pocket's rim, holds its closed form (`sweep`'s
`a_pocketed_flat_wall_is_measured_meshed_and_cut_again`).

## 2026-12-24: the chords on a spline wall are stored whole (SECT)

`chord_join::cut_arc` is gone, and the lane reads those chords' images over
their spans. An image cut at its edge's end leaves the end an ulp off the
chart's own edge, and the straight side it shares the vertex with then ran
an ulp across a knot: `composite_piece` charged that side's whole column
at every round, a floor of 1e-3 to 1e-1 on a volume. A side that runs
along a knot is read up to the knot now, and charged for the strip past it
(`trimmed.rs`, `composite_piece`).
