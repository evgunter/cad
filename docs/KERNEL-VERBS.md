# What the kernel cannot model yet

This is the register of modeling operations that the kernel lacks, and
of the limits of those it has, each with what stands in the way. It
schedules nothing: the tracker does (`work/STATUS.md`). What an existing
operation does is on its own page (`crates/sweep/README.md`,
`crates/geom-brep/README.md`, `crates/topo/README.md`).

**Everything here refuses, typed, and names what is missing** (DESIGN
`[failure.taxonomy]`), or is simply not offered.

## Missing operations

| Operation | What stands in the way | What serves meanwhile |
|---|---|---|
| **Offset of a finished solid** | the pass exists (`topo::offset_surfaces_together`), but it is stated against each surface's own normal, on a body still being built. No door takes a finished body and a distance | `shell` |
| **Variable-radius fillet** | the canal surface, (f) below | |
| **A fillet that ends in the middle of an edge** | nobody has needed one yet. A ball's cap is the presumptive first form (`crates/sweep/README.md`, A3-3) | fillet the whole edge |
| **Asymmetric chamfer** | `chamfer_edges` takes one distance, and would take two | |
| **Draft of a curved wall**, or of a plane wall beside a curved face | the cone that a drafted cylinder becomes, and its sections with tilted planes (`docs/DRAFT-DESIGN.md` has the table) | `topo::draft_faces`, and a document's draft, on plane walls among plane neighbours |
| **Hole features**: counterbore, countersink, tapped hole | the vocabulary only, since each is booleans and patterns | subtract a placed cutter |
| **Thread** | a section sweeps along a screw into a finished body (`sweep::screw_sweep`, `crates/sweep/README.md` `[sweep.screw]`), which a document and Python write (`SweepMotion.screw`), and a boolean cuts its walls by planes square to its axis (a tap through a plate, a die) and by cylinders about it (a crest turned down, a hole drilled out, a shank on its end), but not by a cone or by a cylinder exactly as wide as its crest or root yet | keep the other part's faces at the thread square to its axis, round about it and a little wider or thinner than its crest and root, or clear of it |
| **Sweep along a free curve**, such as a spline | no surface holds it exactly, so its walls would be fits certified within ε of the solid that the section covers (`crates/sweep/README.md` `[sweep.frame]`), and none is built (`work/lathe/a-sweep-along-a-free-curve-has-no-certified-wall.md`). Along lines and arcs in one plane the sweep is exact (`path_sweep`), and along a screw it is a certified fit (`screw_sweep`) | loft copies of the section placed along the curve (`sweep_places`, `loft_body`). That goes through the copies, and may leave the curve between them |
| **Sweep whose section scales or varies** | no operation does it in one call | place each station by hand, and loft |
| **Sheet and wire bodies** | bodies here are solids (DESIGN `[topology]`). This needs a design first | a thin solid |
| **Loft to a point** | a loft's section is a profile, and a point is not one. Two cases need no loft: over a circle it is a cone, over a polygon a pyramid | revolve; planes |
| **Loft between sections of several regions** | nothing says which region of one section goes with which of the next, so it refuses. Extrude, revolve and the path sweep take several | loft each region alone, and unite |
| **Rib, text** | nothing but the work | profiles and patterns |

## Limits of the operations it has

**Booleans.** Two faces that meet are joined along the section of their
surfaces, and almost every pair of kinds has one
(`crates/topo/src/boolean/section_table.rs`). A pose that the join
cannot read refuses, naming both faces. It never falls through to a
containment verdict, because a curved face can enter a solid between its
vertices with no vertex noticing. Still missing are:

- a sphere centred on a cone's axis, a torus coaxial with a cone, and
  two cones of one aperture on parallel axes
  (`work/sectcone/the-cone-poses-read-elsewhere-have-no-germ-frame.md`).

**Fillets and chamfers.** The support pairs are the tables in
`crates/sweep/src/blend/arms.rs` and `crates/sweep/README.md`. Both verbs
take any two of a plane, a cylinder, a cone, a sphere and a torus that
share the axis their edge runs round. A blend
between two coaxial surfaces of revolution is itself one, so where the
part is still a profile, an arc in the meridian says it exactly and
needs no fillet.

**Shell.** Every wall moves at once, and each corner is solved from its
moved surfaces. A corner refuses where they give two equally near roots,
or meet nearly tangent.

**Lofts and sweeps.** Consecutive sections must stack. A slab that turns
by π or more, or whose far section leans back across its own step,
refuses and names the slab. The second check is conservative, and
refuses some lofts that would be valid. More sections cure the first.

**Spheroids.** An ellipse arc centred on the axis, with one of its own
axes along it, revolves to a spheroid. The lily's bud is built from one
(`demos/tour/src/lily.rs`). A plane that crosses one cuts it, whichever way
it leans, and a plane-faced body combines with it under every operation.
Still missing are:

- a plane that only touches one, and a flat face's edge that nicks its
  wall
  (`work/ovoid/a-spheroid-meets-a-plane-wherever-a-sphere-does.md`);
- an offset (so a shell), a blend, and a section with a curved face
  (`work/ovoid/a-spheroid-face-has-no-offset-blend-or-section-with-a-curved-face.md`);
- reading one back from STEP, which export writes
  (`work/exch/a-surface-of-revolution-is-refused-at-import.md`);
- the wall of an ellipse arc that is no spheroid: revolved off the axis
  or tilted to it
  (`work/splinewall/the-revolve-mints-the-exact-nurbs-wall-where-no-kind-fits.md`),
  or extruded, lofted or swept
  (`work/splinewall/extrude-loft-and-sweep-mint-the-wall-of-an-ellipse-or-spline-segment.md`).

**Mass properties, meshing and export** each refuse where they cannot
certify, on their own pages.

## The standing frontier

These are cited by letter. The letters that are missing are done.

- **(c) Curves with no exact image in a face's chart.** Each stores a
  projected and certified one. A pose that the projection does not cover
  yet refuses `NoGeneralLane`, naming why.
- **(f) The canal surface**: an approximating band for a rolling ball
  whose centre runs along neither a line nor a circle
  (`crates/sweep/README.md`, "What a blend means"). A fillet along a run of
  edges that closes on itself has one. Two are missing:
  - a chamfer, which refuses `ChamferArmUnsupported`
    (`work/canal/a-chamfer-along-two-crossing-cylinders-refuses.md`);
  - a run that ends, which refuses `SpineUnsupported`
    (`work/canal/a-fillet-along-a-general-edge-that-ends-is-not-carved.md`).
