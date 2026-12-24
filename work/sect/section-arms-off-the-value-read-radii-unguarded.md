---
id: section-arms-off-the-value-read-radii-unguarded
kind: issue
title: The C5 arms the section value does not hold yet, and the frames over them, read radii not guarded definitely positive
status: closed
opened: 2026-10-27
closed: 2026-12-24
priority: P2
cost: M
---


Found by `the-section-of-a-surface-pair-is-one-object` (2026-10-27),
applying `cylinder-sphere-tangency-is-decided-twice-…`'s radius ruling.

## Measured

The ruling — a radius not definitely positive refuses
`DegenerateOperand` — holds on the section value's one arm
(`geom_brep::CylinderSpherePose::decide`, `cs_cylinder_radius`,
`cs_sphere_radius`) and on `cone_cylinder_section`
(`coc_cylinder_radius`). The arms the value does not hold yet read a
stored radius unguarded:

- `geom_brep::plane_cylinder_section`, `plane_sphere_section`,
  `sphere_sphere_section` and `cylinder_cylinder_section`: no radius
  question before their pose trileans.
- `topo::boolean::join::cylinder_pair_axes` levers
  `bool_germ_frame_axes_parallel` on the signed `r1.max(r2)` (the
  frame's `FrameExtent::Radii` and `Wall` arms), so a negative stored
  radius shrinks the lever.
- `topo::boolean::section_cert::classify`'s sphere, sphere pair and
  cylinder pair arms read radii as stored.

Bodies at rest hold `r > 0` against ZERO (tier-3 check 1), so a radius
in `(0, band]` validates and reaches these arms.

## What a fix has to supply

Each arm's radius guard, the section value's posture, as the arm moves
into the value (`plan.md` steps 2 and 3), with the frames and the
classifier's arms retiring behind them.

Moved from SECTRUNG to SECT on 2026-11-02, by `git mv`, when SECTRUNG merged back into SECT: the track budget now counts only the P0, P1 and unbanded rows a sitting dispatches (Ev, in chat, 2026-11-02), so SECT and the three tracks cut from it (SECTTAIL, SECTRUNG, SECTSITE) came in under one budget.

## 2026-11-02: a cited site retired (SECTARMS stage 3)

Branch `sectarms/cylinder-join-reads-value` retires `topo::boolean::join`'s
`cylinder_pair_axes`, `cylinder_pair_frame`, `crossing_cylinder_reading`
and `parallel_radical_plane`. The join now reads two cylinders on the
section value (`join::cylinder_read`), and the parallel lane takes its
plane from `geom_brep::CylinderCylinderPose::rulings_plane`. The hit
above that cites one of those sites no longer exists. The rest of the
row stands as filed.

## 2026-11-02: the rulings plane retired too (SECTARMS stage 3b-i)

Branch `sectarms/cylinder-carried-closed-form` retires the parallel
lane's plane: `geom_brep::CylinderCylinderPose::rulings_plane` and
`topo::boolean::join`'s `GermLane::Rulings`, `rulings_are_straight` and
`rulings_normal` are gone. A parallel cylinder pair now rides its
carried rulings (`chord_join::carried_chord_spec`'s closed-form arm).
The note above that names the rulings plane no longer points at live
code. The rest of the row stands as filed.

## 2026-11-23: the plane × cylinder guard landed; one arm panicked (GERM)

GERM's `germ/conic-constructions-audit` adds `pc_cylinder_radius` to
`geom_brep::intersect::plane_cylinder_classified`, the
`coc_cylinder_radius` shape. It was owed sooner than the others: with a
plane square to the axis and a cylinder of radius `−1`,
`pc_rim_alignment` reads `‖axis×normal‖·r = −0` as `Zero` and the rim
was stated at the stored radius, which `geom::Circle::new` panics on.
`plane_sphere_section` and `sphere_sphere_section` do not panic on a
radius of the wrong sign (their gap rows decide factors that imply it),
so they still wait as filed. What an infinite radius does at every arm
is `work/germ/no-sign-decision-gives-a-conic-a-finite-size.md`.

## 2026-12-01 — names this file cites that GERM S3a retired (PR 7998)

`pc_cylinder_radius`, `coc_cylinder_radius`, `cs_cylinder_radius`, `cs_sphere_radius`: retired with the section arms' radius guards on a cylinder
and a sphere. Such a radius is decided once, where its surface is
minted (`geom::Radius`, under a row of `geom::rows::RadiusMint`), and
no section arm reads its sign. What this file says of those names is
the state before that; what it says of a torus's tube or ring stands.

## Closed (2026-12-24, tracker clean-up): fixed

`Surface::Cylinder` and `Surface::Sphere` hold a `geom::Radius`, decided positive once where the surface is minted (`crates/geom/src/surfaces/radius.rs`, PR 7998). No section arm can receive an unguarded radius, so the arms need no guard of their own. The other two sites it names, `cylinder_pair_axes` and the certificate's own arms, retired into the section value.
