---
id: a-spheroid-face-is-read-by-every-reader-at-rest
kind: unit
title: A body with a spheroid face is at rest: every reader that tier 3 asks takes the spheroid, and none refuses it by its kind
status: closed
opened: 2026-12-26
closed: 2026-12-27
priority: P0
cost: H
parent: an-ovoid-cannot-be-authored
pr: 11690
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

- 2026-12-26 — **Lands last, and takes the mesher's test support out.** `topo::test_support::stretched_along` (`crates/topo/src/test_support_fixtures.rs`) and `EdgeCurve::restate_on` (`crates/geom-brep/src/certify.rs`) stretch a sphere's body into a spheroid's that is not at rest, for `crates/mesh/src/spheroid_rows.rs` and one row of `join.rs`. Once bodies with spheroid faces come to rest, those rows take real ones, both doors go, and `tessellate_impl` can ask for a finished body again. With them goes the last bullet of `a-spheroid-face-tessellates-within-its-own-sizing-theorem`: every body that the revolve builds meshes watertight, within δ, the full ones inside `4/3·π·a²·c`'s bound.

- 2026-12-26 — This row lands last, so it also holds the revolve's own bodies for the units that landed on stretched spheres: a mesh within its certificate (PR 11524), the volume and area by Pappus (PR 11566), the STEP file (`a-spheroid-writes-exact-step-as-a-surface-of-revolution`), and a section's centre on an ellipse arc (PR 11541, `section_centre`).

- 2026-12-26 — **Which reader takes which: no reader takes a foot, and none took a design choice.** On the surface alone: normals, curvature, the region doors' elevation (the residual's sign), and the images of parallels and meridians. A bound with its side proved: the edge certificate, a curve's incidence and clearance (`geom::cover::off_spheroid`), and the point-in-face door, by a contraction onto the lesser sphere. What needs a foot refuses as before: a ray's crossing, sections, offsets, blends.
- 2026-12-26 — **`unbuilt_kind` is gone.** What is left of it is `geom_brep::unprojected`: an edge that is neither a parallel nor a meridian has no image on a spheroid's chart, and refuses for that alone.
- 2026-12-26 — **The bound inside was low by up to `a/c`**, so a curve 10ε inside a 10:1 spheroid could read as on it, and the axis beside a prolate dome's pole could not be cleared. The ball of the least radius of curvature, which rolls inside, makes it exact to first order there too.
- 2026-12-26 — **The mesher's test support is out**: `stretched_along` and `restate_on` are gone, and the mesh, volume and area rows take bodies that the revolve builds, the lily's bud against Pappus among them. The STEP file's row waits for `ovoid/spheroid-step`.
- 2026-12-26 — **The STEP writer's test support goes too.** `topo::validate::unconfirmed::restated` (`crates/topo/src/validate.rs`) hands the writer a finished body restated with geometry that the at-rest gate does not read, for `crates/step-export/tests/a_spheroid_writes_as_a_surface_of_revolution.rs` and the three spheroid fixtures. Once spheroid bodies come to rest it goes, and `stretched` in `crates/step-export/tests/common/mod.rs` with it: those rows and fixtures take the revolve's own bodies, and the fixtures join `fixture_corpus` with their `KERNEL_*` lines. A cavity walled by a spheroid is read back too, once its volume is measured: its face is written `.F.` in a shell that is written reversed, and no test reads that yet (`a_cavity_walled_by_a_spheroid_refuses`).
- 2026-12-26 — **A ray's crossing is read, which corrects the first line above.** On a spheroid the ray's crossings are the unit sphere's under the chart's stretch, so a point is placed against a spheroid's body, and a cavity that runs out through a spheroid's shell is refused. What still needs a foot refuses: sections, offsets, blends.
- 2026-12-26 — **A point on the surface is one read so by a distance from above** (`geom::cover::to_spheroid`), and `off_spheroid`, the distance from below, is for clearance alone. Read by the bound from below, a point off the surface could read as on it.
- 2026-12-26 — **The STEP writer's test support is out too**: `restated` and `stretched` are gone, the rows and the three fixtures take the revolve's bodies, the fixtures are in `fixture_corpus`, and a pit's and a cavity's wall are read back.

- 2026-12-26 — **From SCALAR** (PR 11362): the corners that a face has at a spheroid's two poles are counted as at a sphere's (`PoleCorners`, `crates/topo/src/spline_trim.rs`). The closed form reads its side since 48582ae0d91; the point reader does not, since `TrimChart::revolved` has no spheroid, so check 6 still refuses by its kind a face that the closed form leaves. Once it has one, put the spheroid in `with_two_poles` (`crates/topo/src/spline_trim/side/revolved_rows.rs`), whose rows then ask its side of every lune, and give `a_ball_drilled_through_its_seam_meets_a_wedge_over_both_poles` (`crates/sweep/tests/a_wall_drilled_through_its_seam.rs`) a drilled spheroid beside the ball, which no Boolean takes yet.

- 2026-12-27 — **Closed: PR 11690 is on main.** Of the "From SCALAR" line, the point reader takes the spheroid and `with_two_poles` holds it. The drilled spheroid beside the ball is `a-drilled-spheroid-meets-a-wedge-over-both-poles`.
