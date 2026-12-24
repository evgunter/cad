---
id: a-rim-locus-tangency-through-two-faces-interiors-mints-no-face-face-row
kind: issue
title: A glued tangency along a circle (a rim locus) that runs through both faces' interiors mints no face–face row: the interiors read runs on line loci only
status: closed
opened: 2026-10-13
closed: 2026-12-24
priority: P2
refs: [dev1-cylinder-sphere-circle-locus-arm, the-line-torus-door-misses-silently-within-the-band]
cost: M
---


Found on PR 4921's review (`contacthold/face-face-touch-row`), disclosed
there as a seam.

## What

The glue door's tangency (`boolean::verify_tangency`) reads whether its
locus runs through both faces' interiors
(`boolean::locus_through_both_faces`) only where the locus is a line:
`overlap` is set in the line arm alone, and the rim arm (the
`TangentLocusError::Unsupported` fallback through
`rim_wedge::shared_rim`, `rim_wedge::Locus::Rim`) leaves it `None`, so
`interiors` is `Ok(false)` and `verify_declared_contacts` puts no pair
in `VerifiedGlue::touches`. A glued tangency along a circle whose
interior lies inside both faces (two coaxial surfaces of revolution
kissing along a parallel, e.g. a torus resting in a cylinder's bore
away from either face's rim) mints no face–face row
(`ReductionContacts::ff`), and C7 (`crates/topo/README.md`) records
every curve touch through a face's interior as a face–face record.

Not measured on a fixture; read from the code. Most rim tangencies the
door reaches today run along a face's boundary circle (the edge form,
carried by edge records), which is why the line arm came first.

## Owed

A fixture whose rim tangency runs through both faces' interiors; the
read over the circle (the certificate schedule over `[0, 2π)` or the
faces' common azimuth span); and the face–face row minted from it as
the line case does.

## 2026-10-19 — the gap is earlier than the interiors read

Read on main `ebe4a2b2b2` while starting this unit (`contacthold/rim-locus-ff-row`, nothing pushed). The rim arm's `interiors: Ok(false)` is right, not a skipped read:

- `rim_wedge::shared_rim` matches only where each face has a **boundary** circle on the shared carrier, and `glued_tangency`'s `route_rim` admits only `RimRouting::Seam` with `rim_wedge::departures == Opposite`, which needs an edge along every stretch where the faces touch. A locus through a face's interior is `Departure::NoEdge`, refused `Unrouted(UnsupportedDeclarationClass)`; opposed normals (a kiss) are `RimCuspArmUnbuilt`. So no glued rim tangency has a point inside both faces.
- A circle through both interiors has no witness locus at all: `geom_brep::tangent_locus` derives lines only (plane×cylinder, parallel cylinders), and `crates/geom-brep/src/locus.rs` keeps the coaxial circle arm out until a consumer exists.

Poses, all refusing before any record could be minted:

- A torus (major 2, minor 0.5, axis y) resting on a plate whose top is `y = -0.5`: ∪ in both orders, ∖ and ∩ refuse `CurvedBooleanUnsupported { kind: Torus }`.
- A ball of radius 1 in a bore of radius 1: ball ∪ tube escalates `ArcCylinderRoots` (`conic_quadric_disc`); tube ∪ ball refuses `CurvedPierceUnsupported`.
- A torus in a bore of radius 2.5: both orders refuse `CurvedPierceUnsupported` (the seam meridian crosses the contact circle).

Parked behind TANG's `dev1-cylinder-sphere-circle-locus-arm`, which holds the general form (a tangent locus over a `Curve3`). Once that arm derives the circle, the face–face row is the overlap read over the circle (`locus_through_both_faces` already walks a certificate schedule) at the pair door and the fold step, and the census's `tangent_pair_at_rest` gains the same arm so op and census keep one reading.

Moved from `work/contacthold/` to `work/tang/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live. Priced M (it carried no cost).

## 2026-12-01 — the circle is glued; the cylinder × torus pose remains (`tang/circle-locus-arm`)

The glue door now glues a coaxial pair tangent along its circle
(`geom_brep::coaxial_tangent`) and reads the overlap over the circle's
whole turn, so the face–face row is minted where the circle runs
through both faces' interiors, and the census's `tangent_pair_at_rest`
reads the same circle: a ball in a bore of its radius and a torus on a
plate build their unions as two solids carrying that record, 3′ valid
(`crates/sweep/tests/a_coaxial_kiss_along_a_circle.rs`).

What remains is the third pose, a torus in a bore of radius 2.5
(cylinder × torus): every op refuses, `FallbackExtentUnsupported` with
the torus first and `CurvedPierceUnsupported` with the block first,
at rest and turned (`a_torus_in_a_bore_refuses_typed`). The bore's seam
rulings cross the circle beside the torus, so the no-crossings pass
keeps R-tan until GERM's line × torus door stops missing within the
band, and the ruling's own touch, read off the glued circle, does not
settle at the crossing layer. Both are the work.

The guard moved to the glue door on PR 7987's delta check, so the pose
is no longer glued. With the torus first it refuses
`CurvedPierceEscalated`. With the block first it refuses
`CurvedPierceUnsupported`, or escalates when turned at 1e-12
(`refuses_by_its_order`).

## Closed (2026-12-24, tracker clean-up): merged into `the-line-torus-guard-refuses-buildable-coaxial-cylinder-torus-poses`

The circle locus and its face–face row are built (PR 7987). The one pose left, a torus in a bore of radius `R + r`, is held out by the same glue-door guard and opens with it.
