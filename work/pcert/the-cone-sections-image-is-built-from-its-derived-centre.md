---
id: the-cone-sections-image-is-built-from-its-derived-centre
kind: issue
title: A cone section is born anchored at its near vertex, and its FocalSection image is still built from the derived centre and the semi-axis: the envelope reads their disagreement, 50 to 95 u of the section's size on a flat cone
status: closed
opened: 2026-11-20
closed: 2026-12-14
priority: P3
cost: M
---


Filed by ONEROUND's `oneround/anchored-conic` (2026-11-20); here
because `crates/geom-brep/src/pcurve_cache.rs` and its cone-image row
are this program's ground.

`plane_cone_section` now mints its ellipse anchored at its near
vertex (`ConeTilt::near_vertex`), where it stands on the plane and
the cone to the rounding of its own coordinates. The ellipse's centre
is derived from that anchor, `anchor − u_ref·semi_u`. The
`FocalSection` image (`derive_class_zero`, and the certificate's
envelope) is still built from the centre and the semi-axis, each of
which is read through the small `K = c² − sin²α`.

Measured, `pcurve_cone_section::a_flat_cones_section_images_and_certifies_at_its_own_resolution`
(half-angle 1.55, height 0.1, the plane `f·(π/2 − α)` off square),
the envelope in `u` of the section's size:

| f | centre-born, the base | anchored | the anchor summed `centre + toward·a` |
|---|---|---|---|
| 0.5 | 36.1 | 50.2 | 36.1 |
| 0.8 | 31.4 | 81.3 | 86.8 |
| 0.9 | 30.4 | 94.6 | 30.4 |

The derived centre lies within 1e-15 of the old one (3.3e-16,
1.1e-15, 8.9e-16 m at semi-axes 3.3, 6.8, 12.9), so the growth is
not the centre moving: it is the image and the carrier now
disagreeing by the rounding of `centre − (anchor − u·a)`, where
before both read one stored centre. The row's ceiling went from 48 to
104 `u`, fitted, with its mutant (the anchor 30 `u` of the semi-axis
back along the major axis reads 42, 160, 82).

To try: build the image about the anchor, as the carrier is (the
vertex's azimuth and height on the cone are well-conditioned where
the centre's are not), so the envelope is again the two forms'
rounding at the arc's scale.

## Narrowed by `conic/chart-image` (2026-12-13)

That unit states the section's PLANE chart image from the point the ellipse stores (`geom_brep::Channel::Along`, check 4's `plane_along_envelope`) and reads the cone's incidence (`cone_conic_incidence`'s lowest height) from the ellipse's height polynomial. The `FocalSection` image itself, its slant channel `v0 + va·cos t + vb·sin t` and the envelope lemma's `v0` arm, is still built from the derived centre: `derive_class_zero`'s cone-ellipse arm keeps its `#[expect]`, naming this row.

Measured there, on `plane_cone_section`'s near-parabolic sections of the cone of half-angle `0.5` (the plane tilted `δ` off the opposite generator, the edge `±0.5/b` about the anchor; the arc on the cone to 1.3e-16 m by a 60-digit oracle on the stored numbers): `chart_pcurve` then `PcurveCache::certify` on the CONE refuses on check 3 (`MapResidual`) from `a = 4.2e7` at ε 1e-9 (escalated, 4.4e-9) and from `a = 4.2e4` at ε 1e-12 (escalated at 4.2e4 and 4.2e5, `ResidualExceeded` from 1.4e6). The same sections' plane images certify at every size. So the cone image's refusals are false refusals, traced to the image's centre-form slant channel; the row is the one place they are owed.

## Closed by `conic/chart-focal` (2026-12-14)

The `FocalSection` image of a cone section is now built from the point the ellipse stores. Its slant is the section's height polynomial over `cos α` (`Channel::Along`), its vertex is `point_at` of the stored phase, and its `β` is read from the vertex's radial. The cone arm of the envelope lemma (`focal_cone_vertex_envelope`) is read about the vertex: `H − C` comes from the section's heights, and the remainder `R` likewise. The envelope is the less of two splits, the image's own `A` and the slant's mean. `derive_class_zero`'s `#[expect]` no longer names this row; it keeps the rim circle alone.

Measured on this row's own fixture, `a_flat_cones_section_images_and_certifies_at_its_own_resolution`: the envelope reads 15.9, 20.9 and 11.4 `u` of the section's size at `f` = 0.5, 0.8, 0.9, at both ε. That is down from 50.2, 81.3 and 94.6 anchored, and below the 36.1, 31.4 and 30.4 of the centre-born base. The ceiling `FLAT_IMAGE_ULPS` falls from 104 to 32.

The near-parabolic `plane_cone_section` arcs that `conic/chart-image` measured now certify on their cone at every size the section is minted at: `a` to 4.2e7 at ε 1e-9, and to 4.2e8 at ε 1e-12. Each is judged against 60-digit oracles of the arc on its cone (≤ 1.22e-16 m) and of the stored image against its arc. The one size past that, `a = 4.2e9` at ε 1e-12, refuses rightly: the stored image misses its arc by 1.29e-12 m because its `β`, a double, cannot hold the section's Kepler parameter finely enough. The table is in the PR.

