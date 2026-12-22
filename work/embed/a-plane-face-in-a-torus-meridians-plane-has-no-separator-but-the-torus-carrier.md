---
id: a-plane-face-in-a-torus-meridians-plane-has-no-separator-but-the-torus-carrier
kind: issue
title: A plane face lying in a torus meridian's plane is parted from the torus by no separator: every one through the shared meridian vanishes on the torus's line past the edge, and implicit_of has no Torus arm
status: closed
opened: 2026-12-06
priority: P1
cost: M
branch: embed/torus-carrier
closed: 2026-12-13
pr: 8652
---


## Finding

From `embedchart/reflex-corner-few-ulps` (2026-12-06), tracing
`work/embedchart/a-cell-a-few-ulps-short-of-a-shared-edges-line-reads-its-end-with-no-zero.md`
on its measure branch `embedchart/reflex-corner-few-ulps-measure`
(`TMP_GATE`, `TMP_TR`, `PROBE_A`; dev opt-level 1).

**Witness:** `sweep::all germ_plane_torus_chord::a_box_edge_piercing_a_one_face_torus_builds_its_true_body`,
6/60 through the census door's validate door (8/78 with the geometric
door), on main `a1e38e0f`: torus `7v3` against plane `10v1` across the
meridian arc `17v1`, and `10v7` against `11v3` across `25v1`,
`Uncertified`, `Departure`, at the depth floor.

**Why no separator parts them.** The plane face holds the meridian arc
`17v1`, so it lies in that meridian's plane. The torus's chart line
`u = π/2` is that meridian circle, and past the arc's ends it is torus
interior (at `13v1` a reflex corner; at the arc's other end, `v = π`,
the line runs on). So every separator `departure` offers
(`crates/topo/src/injective.rs`, `planes_through`, `graph_of`, the
carrier arm over `implicit_of`) vanishes along the torus's whole line
through the shared edge's end:
- the planes through the meridian read the plane face `None` (it is on
  the plane) and the torus `None` or one-sided;
- the plane's carrier (the carrier arm) reads the torus `None` at the
  corner, and does not read a side run on past the shared cell
  (`Zero::Past`, `past_read`), so the face-side cells at both ends of
  the arc are unsigned too;
- the graph reads the torus `None`.
`PROBE_A` (the shared edge's end named `Point(XHi, YLo, 13v1)` by a
two-sided touch) names the zero but moves nothing (8/78): the corner's
departure along `v` is zero on every one of them.

The deepest refusing cells, all at one depth: torus
`u ∈ (7.847845710822941, 7.853981633974484)`,
`v ∈ (4.250678993310055, 4.26295083961314)` (zero `None`); and
`Past(XLo)` on `u ∈ (7.853981633974484, 7.860117557126026)` at
`v ≈ 4.26` and `v ≈ π`, with their mirror images at the `3π/2`
meridian (`16v1`).

**What would part them.** A separator the plane face is strictly off
near the arc: the torus's own carrier. The carrier arm needs no
presentation of the separating face, so the torus carrier signing the
plane's `Curve` piece would cover every one of these cells. But
`implicit_of` (`crates/topo/src/injective.rs`, `fn implicit_of`) has
no `Surface::Torus` arm: the torus implicit is quartic, and its sign
reading and its `parts` lever are new (the lever is EMBED's ground).
Compare `work/nurbs/implicit-surfaces-cone-and-torus-arms-have-no-production-caller.md`.

## Measured and landed (2026-12-06, `embed/torus-carrier`)

`implicit_of` answers for a ring torus, `ψ` the distance to the spine
circle less the tube, with `Psi`'s arms and `Trig::psi`'s quartic bound
(`|ψ| ≤ |Q|/(r(R² − r²))`); a spindle sheet answers `None`. The witness
reads 8/78 → 0/78 through the census doors (`test` profile, f64): both
pairs certify by the carrier arm, the plane's meridian piece a
`Zero::Curve` read `Departs::At` and parted at lipschitz 1, with no new
lever or concession. Pinned: `germ_plane_torus_chord::the_box_edge_piercing_a_one_face_torus_is_embedded_with_its_meridian_pairs`,
`injective::torus_carrier_rows`. Across the sweep's embedding rows (both
scalars, default ε, 1e-6, 1e-12) 50 pinned refusals in
`a_reflex_corner_on_a_cells_side` and `a_torus_wall_corner_against_its_cutting_plane`
certify at the default ε and 1e-6 (fewer at 1e-12), each a valid
boolean result, re-pinned per ε; no crossing certifies.

## Re-read on main `c92f4d1355` (2026-12-12)

Main alone now embeds the witness: the row above passes on bare main
(gate env, default ε, 27.9 s). The two pairs no longer need the torus
carrier; on the branch the carrier arm runs first and answers them.
What still moves only with the arm, against main's own pins: the
coaxial seam at `Interval` (30 poses at the default ε and 1e-6; at
1e-12 `A ∪ B` as built and on non-dyadic coordinates), the mirrored
vertex-on-the-face and notched half donut at `Interval` at the default
ε and 1e-6, the bar less the ring (main had embedded the ring less the
bar), and the pierced ring in the poses `pierced_holds` names.
Re-pinned per ε on main's walk. Merging main `8746f5475b` (its
`corner_cut`) put the bar's mirrored poses at `Interval` back to
refusing, and its own reading embeds the mirrored `f64` poses.
