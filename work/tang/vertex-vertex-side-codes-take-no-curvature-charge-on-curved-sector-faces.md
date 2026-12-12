---
id: vertex-vertex-side-codes-take-no-curvature-charge-on-curved-sector-faces
kind: issue
title: The vertex-vertex lane reads a bound's side against a curved sector face's tangent plane with no curvature charge, where the pierce lane charges it
status: closed
opened: 2026-10-01
closed: 2026-12-06
priority: P3
cost: M
pr: 8579
---

## What

Two lanes read a sector bound's side against a face through the same
primitive, `boolean::sectors::side_code`, and disagree about whether
the face's curvature is charged.

- The pierce lane (`boolean::vtxfac`, the `side_code` call that builds
  `entries`) passes the pierced face's smallest radius of curvature
  (`geom_brep::min_radius_of_curvature`). A definite first-order
  verdict stands only where some point of the bound clears the band
  after the sagitta (`side_code`'s doc).
- The vertex-vertex lane (`boolean::sectors::pair_codes`) passes
  `NO_CURVATURE` against the other sector's `normal`, and
  `NO_CURVATURE`'s doc calls that reference "a FLAT datum". But
  `sector_face` admits `Cylinder`, `Sphere` and `Torus` sector
  carriers, so on a curved face that normal is the tangent plane's,
  and no charge is taken.

So a bound departing a curved sector face within about
`2·sqrt(band/R)` radians of tangent reads a definite side in the
vertex-vertex lane, and refuses `CurvedSectorSideUnsupported` in the
pierce lane.

## Measured, partly

Found by reading the code (the REACH slab-cut sweep, 2026-10-01). The
PR's dual review then ran 16 vertex-vertex touches (a bar corner on a
cylinder's rim vertex, one edge leaving within `1e-2` to `1e-6` of the
wall's tangent plane): every one that built was correct, and from
`1e-4` down they refused (`CurvedPierceUnsupported` or an escalation).
Which of them reached `pair_codes` was not traced, so whether the
missing charge can produce a wrong body is still unknown. A
definite first-order sign is the bound's correct side near the vertex
whatever the curvature, so what is in question is whether that side
is resolved at the band, which is what the pierce lane's charge
certifies.

## Home

REACH (it claims `crates/topo/src/boolean/sectors.rs`, with CLEAVE,
GERM and HONE). First step: build a vertex-vertex contact between a
curved face and a bound that leaves it nearly tangent (a box corner
touching a cylinder wall, the box's edge tilted to within a few `1e-5`
of the wall's tangent plane) and read where it lands.


## Lane finding (2026-11-01, `tangrim/sector-passes-descend`, PR 6253)

Built and measured, then backed out. With `BoolSector` carrying its
face's lever (`PierceLever::of` at the vertex) and `sectors::sector_code`
charging a definite side as `pierce_side` does, three rows of
`crates/sweep/tests/a_closed_conic_in_the_partners_face.rs` that build on
main refused `CurvedSectorSideUnsupported { verdict: Zero(..) }` at the
default ε, the charge's margin decided zero:

- `a_boss_inside_a_hole_sharing_a_vertex_beside_the_tip`: `s = 1e-6`,
  `φ = 0`, tip, A ∪ B, margin `3.0e-13`;
- `short_arcs_at_a_crescents_tip`: both, `s = 1e-5`, A ∪ B, margin `1.0e-11`;
- `short_arcs_at_a_turned_tip_at_the_finest_band`: inside, `φ = 0`,
  A ∪ B, margin `9.0e-15`.

(Measured in the first minutes of the full run; the rest of the suite
was not run with the charge.) The charge is direction-agnostic on
purpose (`bound_side::read`'s doc): it refuses a bound leaving within
about `2·sqrt(band/lever)` of tangent, or too short to witness its slope,
whichever way the face bends. On these short arcs at a crescent's tip
that refuses bodies main builds valid. So the design's item 2, first
bullet ("so the vertex-pair pass gets the MAJ-1 charge too"), is not
landable as specified: it needs either a charge that reads which way the
face bends (no charge where the face bends away from the verdict's side),
or a first-order verdict the charge does not clear read one order down
as a tie is, which is a change to the design and goes to the
orchestrator first.

Moved from TANGRIM to TANG on 2026-11-20, by `git mv`, when TANGRIM merged into TANG: TANGRIM held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one TANG carries.

## Closed (2026-12-06, SPLICE, `splice/germ-plane-since-7920`)

The vertex-vertex lane no longer reads an uncharged first order wherever a bound has a curve behind it.
- A bound's side is read where it goes past the vertex: an edge's span, or a divider's section of its face, against the partner face's carrier, end rule included (`boolean::sectors::side_read`, `geom_brep::curve_face::carrier_distance::departure`).
- Where no departure reads (a cone or spline face, a torus or spline divider, a crossing reading that decides no meeting of the end), the bound's direction is charged at the face's lever as the pierce lane charges it (`charged_read`). A verdict the charge does not clear refuses `CurvedSectorSideUnsupported` rather than descending.

Witness: `review_curved`'s disc slab beside the boss (`r = 0.05`, `c = −0.05`, `θ = 1e-4`), where the uncharged first order read the boss's long edge `In` the disc by 4e-6 at its reach, while past the vertex it stands outside.
