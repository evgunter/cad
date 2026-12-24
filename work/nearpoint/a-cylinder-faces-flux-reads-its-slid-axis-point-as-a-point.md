---
id: a-cylinder-faces-flux-reads-its-slid-axis-point-as-a-point
kind: issue
title: A cylinder face's closed-form flux takes its axial term about the slid axis point, so its real value moves with the place by δ·(â·va)
status: closed
opened: 2026-12-20
priority: P2
cost: M
refs: [the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number]
closed: 2026-12-24
---

Found by `boxfinish/place-node` (2026-12-20), in its census of what
reads a place: the BOXFINISH orchestrator ruled it filed rather than
held (land the place node kind, state this, fix it here).

## What

`topo::props::closed_form_of` slides a cylinder face's axis point to
the foot of the face's mean vertex (`geom_brep::surface_anchored_at`,
under its `anchor_place` expect: "the closed form reads the carrier").
`geom_brep::props::curved::cylinder_face` then forms

    flux = R²·A + (origin − 0)·va,   va = Σ loop_vector_area(edges, origin)

reading `origin`, the slid point, as a point. A slide `δ` along the
axis moves the second term by `δ·(â·va)`, with `â·va` the boundary's
projected area across the axis. That is exactly zero for a boundary
on the cylinder and of the band's order for one on it within the band;
`va` also moves with `origin` where a loop is not closed exactly
(`closing_segments` zero). So the flux's real value depends on the
place at residual order, and it feeds `positive_volume_exact`.

Every DECISION on the slid surface is invariant to the place (the
census in PR body of `boxfinish/place-node`: junction, loop turns and
whole, axis inside, face extent, area side, ring winding, meridian on
surface, the rim and circle classes). The flux is the one reader of
the point as a point. On main the value channel already reads it at
`[x, x]`; since the place node kind the read door reads it too. In
the two-parameter plate (box arm off) the door decided 214 margins
through a place, none of them `positive_volume_exact`.

## Where it goes

Take the place out of the flux: sum the axial term about one
reference the shell shares (so it cancels over a closed shell), or
read the axial component of `va` as the boundary's own rather than
about the slid point. `cylinder_face`'s doc states the dependence
until then. (boxfinish/place-node lane)

## 2026-12-21: measured on the two-parameter plate, and not its stop

BOXFINISH's `boxfinish/plate-past-the-junction` (PR 9719) measured the
place term where it was suspected to stop the plate. The plate was run
with the switch's box arm off, at the leaf `hole_r ∈ [0.17, 0.25]`,
`depth ∈ [0.34, 0.42]`, through check 7's interval re-derivation. Each
half cylinder's flux reads 1.18 wide. Its `δ·(â·va)` is `±0.014`: the
slid `o_z ∈ [−0.27, −0.11]` times `va_z` read `±0.053`, where the truth
is 0. That is 0.06 of the shell's 19.56 of flux width, or 0.3 %. The
cylinder's own width is `va`'s radial part (read `[−0.22, 0.59]`, truth
`2Rd ∈ [0.116, 0.21]`) and its chart area (read `[−3.96, 1.57]`,
truth `−πd`). The planes carry 17.2 of the 19.56. So this row does not
hold the plate. Its dependence on the place stands as filed.
(boxfinish/plate-past-the-junction lane)

## Closed (NEARPOINT, 2026-12-24)

Cured by PR 9570 (`d9347ca7ce`). The flux is now `anchor·va + S(a)`, with `va` summed about the anchor's lever. `cylinder_shape` reads the axis origin only through `axis_foot`'s radial part and offset, which a slide along the axis does not move. It uses only `va`'s radial component, and the rim levels are read against the anchor, so the `δ·(â·va)` term is gone.

The probe was run on main `42074334802`. It took one face and slid its axis origin by δ ∈ {1e-3, 1, ±1e3, 1e5}, over ten cases:
- R 10 strips (far form) and half circles (near form);
- boundaries on the cylinder and 3e-10 off it (in radius and across the axis);
- closed and gapped loops;
- home and tilted axes.

At f64 the flux moved by 0 bit for bit, against a predicted shift of up to 9.4e-4. The one exception was 1.8e-15, on the tilted axis at δ = 1, where the slid origin itself rounds. The area moved by 0 in every case.

At `Interval` every enclosure holds the f64 value. Its width grows with δ on the tilted axis: 6.6e-13 at δ 0, 4.8e-12 at 1e3 and 4.6e-10 at 1e5. That growth is `an-interval-cylinder-reads-its-anchors-offset-at-the-axis-origins-distance`, still open.
