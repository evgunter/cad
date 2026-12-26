---
id: a-torus-face-aims-at-a-fixed-chart-point-that-a-symmetric-pose-holds
kind: issue
title: A torus face aims at the chart point (π, π), which a symmetric pose holds and which can lie on the seam its two faces share
status: open
opened: 2026-10-27
priority: P2
cost: M
---

`crates/topo/src/side_reader.rs` `aim_at` aims a torus face, whole or
trimmed, at the chart point `(π, π)`: the inner equator at the azimuth
opposite the chart's reference. That is a symmetric point of the chart.
A torus whose reference azimuth lies in a mirror plane of the body puts
the aim on that plane, and a ray from it may then take questions that
tie, as the planar and sphere aims did before `flush/aims-ties` moved
them off their symmetric points.

It is unmeasured. No corpus document casts a torus aim: `tube_ring`,
`hollow_tube_ring` and their kin read zero reader decisions. The
normal there is read by the face's own reader
(`face_outward_normal_at`, which refuses a horn or spindle torus).

A trimmed torus could aim as the trimmed sphere does, at a point of a
boundary arc stepped into the face by evaluation alone. A whole torus
has no boundary to step from.

Moved from SIDETIES to HONEJOIN on 2026-11-20, by `git mv`, when SIDETIES merged into HONEJOIN: SIDETIES held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.

## Merged from `a-small-toruss-aims-land-on-its-faces-shared-seam-where-the-quartic-reads-in-band` (2026-12-24)

A measured case of the same aim. `crates/sweep/tests/shell7_r2_probes.rs` `p3b_probe_the_tori_aimed_rays` (ignored), at ε 1e-12: the revolve-door torus with R 1e-10 and r 2e-11 (its tube 4Kε across) is two faces split on its inner equator, and `aim_at` aims both at `(π, π)`, which lies on that equator, the faces' shared seam. Each ray is set aside in band of the ray's quartic ladder (`line_quadric_torus_split` 8.0e-12 on main then, `line_quadric_torus_odd` 7.2e-12 with the near-normal aims). The volume reads the torus, which validates at rest either way. The tori at R 2e-8 and 2e-9 read by ray.

To find with the fix: whether a torus face should be aimed at the middle of its own window, off the seam, as a cylinder's and a cone's are, and whether the quartic on a tube a few Kε across reads at any aim. The seam's own reading is `a-ray-meets-a-curved-faces-edge-in-band-by-each-faces-own-trim`.

## Read 2026-12-26 (nothing run)

Still so: `aim_at` (`crates/topo/src/side_reader.rs`) has one arm for
`FaceGeo::Torus` and `FaceGeo::TorusPatch`, `surface.eval(T::pi(), T::pi())`.
The trimmed case has its region in hand (`FaceGeo::TorusPatch { region, .. }`,
as `root_held` reads it), so an aim from the face's own trim needs no new
data there. The planar arm already steps from a golden section of its first
edge (`loop_aim`). The spline arm is the middle of the chart window, not of
the face's trim, so it is no precedent for "the middle of its own window".
The normal is read afterwards by `face_outward_normal_at` at whatever point
is chosen, so moving the aim touches this one arm.
