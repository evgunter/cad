---
id: a-spheroid-face-is-read-by-every-reader-at-rest
kind: unit
title: A body with a spheroid face is at rest: every reader that tier 3 asks takes the spheroid, and none refuses it by its kind
status: dispatched
opened: 2026-12-26
priority: P0
cost: H
parent: an-ovoid-cannot-be-authored
---

Split on 2026-12-26 from `the-revolve-mints-a-spheroid-from-an-ellipse-arc-centred-on-its-axis`:
the two together are more than one H, and this half needs no profile
with an ellipse, so it does not wait for PR 10614.

## What is true when it is done

- Tier 3 answers of a body with spheroid faces as it does of a sphere's:
  the full prolate and oblate spheroid, a wedge of each, a zone between
  two plane caps, and a spheroid belly between cones, one of them moved
  by 1e3, at every lane scalar that the sphere's body passes at. The
  bodies are made by test support until the revolve makes them.
- The readers that learn it, each the sphere's composed with the stretch
  where the reading is affine-invariant, and its own where it is metric:
  - the curvature reading (`dihedral::curvature_read`), which the wedge,
    the seam, the must-carry rule and the join at rest go through;
  - the edge certificate (`certify.rs`);
  - the point-in-face door (`one_region`, and `FaceRegion::of` in
    `contain.rs`), and `spline_trim`'s chart of a face's side;
  - the pcurves (`pcurve_cache.rs`, `pcurve_cache/projected.rs`) and
    `chart_region.rs`;
  - injectivity, which refuses the kind as `EngineRefusal::Unsupported`;
  - `stands_on` and `off_surface` in the census; clearance; face normals.
- `geom_brep::unbuilt_kind` answers for most of these at once. It goes, or
  is split by what is asked, so that each reader leaves the refusal by
  itself and what is left refuses as it does today.

## Check first

Off the surface the chart's inverse is no foot, and the residual's size
inside is no clearance (the revolve's row has both bounds). Clearance and
the region doors need a true foot. Say which reader takes which: a foot, a
bound with its side proved, or the reading on the surface alone. If one
takes a design choice, **stop and report**.

## Leaves for later

Tessellation, measure, STEP, plane × spheroid, offsets and blends: their
own units. Those refusals stay typed.

Review: **dual**. A new kind's bodies come to rest here.

- 2026-12-26 — **Move the moved body by 990 m, not by 1e3**: at 1e3 it stands partly outside the session box (`SESSION_BOX_EXTENT`) and refuses as `CertifyError::OutsideSessionBox`, whatever its walls. (The revolve's lane.)
- 2026-12-26 — Check 7 needs a volume, which is `a-spheroid-face-measures-its-closed-form-volume-and-area`, on `ovoid/spheroid-measure`: this unit merges it. The pcurves need no arm of their own: a spheroid whose heights are squashed by `a/c` is the sphere of radius `a`, with the same azimuth and latitude, and only the margins are read on the spheroid's own lengths. This branch grew out of PR 10614 and the revolve, so it lands after both.
