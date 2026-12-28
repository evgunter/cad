---
id: the-revolve-mints-a-spheroid-from-an-ellipse-arc-centred-on-its-axis
kind: unit
title: The revolve mints a Spheroid wall from an ellipse arc centred on its axis with a principal direction along it, full and partial, and the body is at rest
status: closed
opened: 2026-11-22
closed: 2026-12-26
priority: P0
cost: H
parent: an-ovoid-cannot-be-authored
blocked_on: [profile-validation-reads-an-ellipse-arcs-pairs-on-the-planar-reader]
pr: 11541
---



Unit 5 of `an-ovoid-cannot-be-authored` (Ev, PR 7289), part 2's door:
"minted by the revolve under two margined verdicts (the arc's centre
on the axis; a principal direction along it)". Ruled text: `docs/DESIGN.md`
`[surfaces]` ("it is what a revolve mints from an ellipse arc centred
on its axis with a principal direction along it"). The precedent is
`Surface::Spindle` stage 1 (PR 6473): the revolve reads the arc, picks
the kind, and the body is at rest.

## What is true when it is done

- `sweep::revolve`'s segment classification
  (`crates/sweep/src/revolve/axis.rs`, `classify_segment`, `WallKind`)
  reads an ellipse segment with two margined verdicts: the centre on the
  axis (the reading `ClearanceDecision::ArcCenter` makes for an arc), and
  a principal direction along the axis (a new named margin, levered to
  metres by the semi-axis it turns). Both Positive mints
  `WallKind::Spheroid`, built in `revolve/surfaces.rs`'s `wall_surface`
  as `Surface::Spheroid` with `equatorial` the semi-axis across the
  axis and `polar` the one along it.
- Either verdict definitely off refuses typed (row 2) naming
  SPLINEWALL's `the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits`;
  either in band refuses as a sliver, as `ArcCenter` does.
- Meridian endpoints on the axis are the spheroid's poles, through the
  sphere's pole machinery (`chart_singularity::singular_points`'
  spheroid arm from unit 1). `radial_extent` and `analyze_contact`
  read an ellipse's interior extremum, not a circle's.
- The readers a revolved body needs at rest learn the spheroid, each
  one the sphere's composed with the stretch where the reading is
  affine-invariant and its own where it is metric (unit 1's census
  says which): the pcurves (`geom-brep/src/pcurve_cache.rs`,
  `pcurve_cache/projected.rs`), the chart region
  (`topo/src/chart_region.rs`, the sphere's region door), injectivity
  (`topo/src/injective.rs`), clearance (`topo/src/clearance.rs`),
  face normals (`topo/src/face_normal.rs`), tier 3
  (`topo/src/validate.rs`).
- Through the public revolve door, each of these builds and is at rest
  (tier 3) at every lane scalar: a full prolate spheroid (a
  half-ellipse closed by the axis), a full oblate one, a partial
  revolve of each (a wedge), a spheroid zone between two plane caps,
  and the lily-shaped meridian (cones and a spheroid belly), one of
  them translated by 1e3.
- The viewer's mate prompt offers a spheroidal face among the faces to
  pick: `pickable` (`crates/viewer/src/placement.rs`) leaves the kind out
  while no feature makes one.
- `mesh::tessellate`, `measure` and STEP export of such a body refuse
  typed (unit 1's refusals) until units 6 to 8.

## Check first

Whether the at-rest readers can take the spheroid as the sphere's
composition without a new chart arm shape in the pcurve layer. If unit
1's census put the pcurve envelope lemma's speed terms on the metric
side, this unit carries the spheroid's own speed bound
(`|∂P/∂v|` between `min(a, c)` and `max(a, c)`). If tier 3 needs more
readers than the census listed, report the list before building past
it; if it needs a design choice (a pole on a chart whose metric is not
the sphere's), **stop and report**.

## Leaves for later

- Off-axis and tilted ellipse arcs: SPLINEWALL.
- Tessellation, measure, STEP, plane × spheroid: units 6 to 9.
- A blend, offset or shell on a spheroid face stays refused (parity
  with the sphere at first).

## Rows and ground

- Changes no other row.
- Crosses LATHE (`sweep/src/revolve/*`), PCERT (`pcurve_cache*`),
  CHARTTAIL (`chart_region.rs`), RESTFRONT and ONEDOOR (`validate.rs`),
  EMBED (`injective.rs`: `a-spindle-sheet-or-an-approximated-face-has-no-window-in-the-injectivity-engine`
  is the spindle's precedent for a window the engine lacks), CLEAR
  (`clearance.rs`). Announce on LATHE's log: the revolve's
  classification gains a kind.
- Review: **dual**: it mints a new kind through a public door and puts
  a new kind's bodies at rest, the widest correctness surface of the
  build. Difficulty **H**.

- 2026-12-23 — Banded P0: lily wall 4 (`the-lily-bud-is-an-ovoid-and-wall-4-is-deleted`) went P0 on request in chat and waits on this, and a blocker takes the band of what waits on it.

- 2026-12-24 — Two facts from the spheroid kind (PR 10328), true off the surface, that this unit meets:
  - **The residual's size is no distance.** At the band it is the distance `δ` to first order. Farther outside it is between `δ/(a/c + c/a)` and `δ`. Farther inside it is at least `δ`, so as a clearance it is on the unsafe side.
  - **The inverse is no foot.** A point `δ` off the surface reads the place on its ray from the centre, up to `(a/c + c/a)/2 · δ` from it: 5δ at 10:1. So a point within ε can read a place outside ε. The azimuth is exact. A door that needs a foot brings its own.

- 2026-12-24 — Two facts from the nearly round leg (PR 10743), which come back where a wall is a sphere or a spheroid, or a round or an elliptic cylinder, by a reading of its semi-axes:
  - **A form taken where the semi-axes read equal has the wrong slope along what parts them.** The sphere's numbers go through `Decide::slope_resting_on` with the signed difference of the semi-axes, as `round_leg::nearly_round` does, so that such a slope is unknown and not a number.
  - **The change of form turns the wall's tangent at its joints, and an edge's certificate reads that turn over `r₁r₂/|r₁ − r₂|`**, which has no bound beside an arc of nearly the same radius. A wall that changes form has to be held to that lever and not to its own radius (`round_leg::turn_in_metres`).
- 2026-12-26 — **Split, and brought up to date.** The readers at rest are a unit of their own, `a-spheroid-face-is-read-by-every-reader-at-rest`, on main. What stays here is the revolve: `SweptSeg` (`crates/sweep/src/swept.rs`) learns an ellipse, which `revolve/axis.rs` and `revolve/leg.rs` refuse today as `RevolveError::EllipseUnbuilt` before `classify_segment` sees it; then the two verdicts, the wall, the poles and the interior extremum. Built on PR 10614. The radii are one witness, `geom::SpheroidRadii`, with no margin on `a − c`. "At every lane scalar" reads as every scalar at which validation answers such a profile. The bodies are at rest once both halves are in, and whichever lands second adds the rows that hold it.
- 2026-12-26 — **What the revolve half holds before the readers land** (`ovoid/revolve-spheroid`). The arc is classified, its wall minted and its meridian placed. The build then refuses for the kind before it reaches tier 3: at a wrap edge (`CertifyError::KindUnbuilt`), or at the first cap rim or join of two walls to ask for a wedge (`WedgeRung::Kind`). So the unit rows (`crates/sweep/src/revolve/spheroid_rows.rs`) hold the kind, the frame, the radii, the sense and which ends are poles, on the classification, and what needs a built body (its trims, and rest) waits for `a-spheroid-face-is-read-by-every-reader-at-rest`. The second verdict reads how far the arc stands off its wall, the centre's distance and the tilt's displacement in one margin: a tilt by φ moves the ellipse by at most φ times the difference of the semi-axes (its support function's steepest slope), so a nearly round arc may stand well askew. An arc that certainly crosses the axis is refused as crossing it wherever its ellipse stands. Nothing here stores a sphere in the spheroid's place: that choice is the profile's, which refuses an ellipse within ε of a circle (`Gate::EllipseSemiAxesApart`) until PR 10743 has it store a circle's arc where one stands in. An ellipse arc that it keeps is a spheroid here, however round.
- 2026-12-26 — **The moved body is moved by 990 m, not by 1e3.** The session box is 1e3 m (`SESSION_BOX_EXTENT`, `crates/geom-core/src/tolerance.rs`), so a body moved by all of it stands partly outside, and its edges refuse as `CertifyError::OutsideSessionBox` before any reader asks for the kind.
- 2026-12-26 — **Closed on the revolve half** (PR 11541). What this row asks of a built body, at rest through the revolve's door, is `a-spheroid-face-is-read-by-every-reader-at-rest`'s, which adds the rows. Since PR 10743 the profile keeps an ellipse arc whose semi-axes read equal or in the band where no circle stands in for it, so the tilt alone no longer says which principal direction lies along the axis: the nearer one is a verdict of its own (`ClearanceDecision::NearerPrincipal`), and one ellipse has one wall in either spelling.
