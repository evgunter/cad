# mesh — design

Ratified design for the certified tessellator, kept beside the code it
governs.

The promise is `docs/DESIGN.md` `[tolerance.chordal]`. Every point of
an emitted mesh lies within δ of the true surface (honestly δ + ε,
plus rounding), and δ bounds that distance and nothing else. If a
triangle cannot be certified, the face refuses typed.

δ does not bound volume. Once δ times a body's area reaches its
volume, a mesh within δ of every face may enclose nothing: two faces
closer together than δ can be met by one sheet. `tessellate` returns
that mesh, as it returns any closed mesh that keeps the promise: closed
is every edge used as often one way as the other. A
reader that needs a solid's boundary asks whether each solid's mesh
bounds a region (`[mesh.boundary]`).

## Every triangle has a winding

`[mesh.winding]`

**Every triangle's winding is outward and resolved above the rounding
of its own positions.** A normal computed from the stored corners
points the way its face does, and would not flip if each coordinate
moved by its evaluation rounding. Shape is not otherwise promised: a
triangle may be thin, and it may be small beside ε.

Outward is each triangle against its own face. It does not say that
the mesh as a whole encloses the body.

- **One definition.** A triangle is resolved when its cross product
  exceeds `cert::rounding_allowance` at its coordinate scale times its
  longest side. It lives in `mesh::validate`.
- **Read where faces join the mesh.** `tessellate` reads it for every
  triangle of every face, on every lane and for a memo hit too. A face
  with an unresolved triangle refuses typed, under its own variant.
  This is the same rule as the certificate's: what f64 cannot stand
  behind is refused, not returned.
- **No ε is read.** The mesh stays a function of (body, δ), as
  `[tolerance.chordal]` rules. Whether a feature is large beside ε is
  a question about the body, and its validation answers it. The
  allowance scales with the coordinates, so the verdict on a triangle
  at the edge of resolution depends on where its body sits.
- **Checked from outside** by a public function beside `check_volume`
  that re-derives it over every triangle. `check_mesh` stays
  combinatorial.

## A solid's mesh bounds a region

`[mesh.boundary]`

**A solid's mesh bounds a region when every edge is used as often one
way as the other, every point off the mesh winds 0 or 1 about it, and
along each triangle the mesh winds 1 just behind and 0 just in
front.** A point's winding is how many times the oriented mesh wraps
it: material is 1 and outside is 0. This is what `topo` says of a
solid, read on its mesh.

- **A crossing fails, and so does a sheet counted twice.** Where two
  sheets cross, some point winds 2 or −1. A sheet counted twice winds
  the same on both sides of its triangles.
- **Triangles may touch, and an edge may carry more than two.**
  Narrowing to a file's coordinates can bring two triangles to touch
  along a line or at a point, or two corners of one triangle to one
  coordinate, and neither is a failure. The read is no stricter than
  the winding, so it does not change if a solid may one day touch
  itself (`[open.self-contact]`).
- **The mesh carries what the read needs.** Each patch names its
  solid, and the mesh its δ.
- **The read is exact, on the coordinates a file holds.** It reads no
  ε, no body and no shell's role. Corners are matched by coordinate,
  as a reader of the file matches them.
- **It is asked of each solid apart**, as the kernel asks embedding
  (`[topology.tiers]`). Solids of one body may touch or overlap, and
  the read says nothing between them.
- **No volume's sign is read.** Two sheets can cross while every sum
  stays positive.
- **`tessellate` does not read it.** A mesh within δ of a body thinner
  than δ may cross itself, and the viewer draws it.
- **The STL writers take only a mesh that passed**, by type, and
  refuse typed, naming δ and what failed: a point, its winding and the
  faces around it, or an edge used more often one way than the other.
  A refusal says that a finer δ may separate the faces, and no more.

## The sizing rule

`[mesh.sizing]`

**Make the mesh as coarse as possible without extra work.** Each lane
(curved, trimmed, NURBS) chooses its grid step from a bound on its own
worst triangle, and takes the coarsest step that bound allows.

- **Each lane has a theorem.** It names the worst triangle the lane's
  triangulation can produce and bounds that triangle's deviation in
  closed form. Depending on the lane, the worst triangle is half a
  grid cell, or a Delaunay sliver beside a point the grid did not place
  (a trim or chord point). The theorem is pinned by a test next to the
  lane's step function. The shape to follow is
  `torus_grid_steps_meet_the_bound_with_equality`.
- **No safety factor.** A step is never shrunk "for margin". Where the
  step can be solved for exactly, its worst triangle lands at δ. Where
  the schedule is discrete (a repeated halving, say), it lands at that
  schedule's coarsest step. ε and rounding sit outside this choice,
  exactly as the promise says ("honestly δ + ε").
- **Derived numbers are written as derived.** A constant that follows
  from a lane's theorem is computed from it, never typed in by hand.
  For example, the NURBS lane's `MAX_RESIDUAL_SQ` is its sliver theorem
  solved for the aspect.
- **Rim chords use the face's grid step.** A rim chord point that the
  grid did not place creates triangles the lattice theorem does not
  cover. So a lane whose theorem is about grid cells chords its rims
  at its own grid step. The chord pass states this once
  (`chords::tighten`): on each chart axis, a boundary's chord count is
  at least its image's speed along that axis times the parameter span,
  over the face's lattice step on that axis. The image is the one the
  face's lane reads: on the curved lane an iso circle, which moves at
  unit speed along its own axis; on the trimmed lane's cone, sphere,
  torus and spindle arms and the NURBS lane the stored row, whose speed
  is `geom_brep::Pcurve::speed_bound`.
- **The lattice keeps clear of the boundary.** The relation between a
  face's boundary and its lattice runs both ways. A boundary chord
  spans at most one lattice step (the rim-chord rule above). A lattice
  node is laid only where the box `BOUNDARY_CLEARANCE` of its own step
  each way, per chart axis, meets no side or point of the trim polygon
  and no crease line but one it is laid on as that crease's own point.
  Nothing is merged or moved, and nothing asks whether two points are
  the same: a node near the boundary is not laid, and the boundary
  point already there serves. A triangle that joins the boundary to a
  node then reaches `1 + BOUNDARY_CLEARANCE` steps, and the bound for a
  boundary run is a function of that reach.
- **A lane without its theorem yet** keeps an explicitly named
  `UNPROVED_HEADROOM` factor at its call site, filed as a debt. The fix
  is to write the theorem, not to tune the factor.

## The mesher's other constants

These are not sizing, and each says which kind it is where it is
defined:
- **structural:** `MAX_ANGULAR_STEP` keeps angle unwrapping unambiguous;
  `MAX_COUNT` caps allocation.
- **quality:** `ASPECT_CAP` (A = 16, `docs/TESS-BUDGET.md`) is a
  heuristic that keeps the NURBS split from choosing a long thin strip.
  It is not a promise about triangle shape, and it can be replaced by
  the criterion it stands in for.
- **quality, and a debt:** `trimmed::BOUNDARY_CLEARANCE` (1/16) is how
  far a lattice node keeps from the boundary, in its own steps. It is
  its own constant: it does not read `ASPECT_CAP`. The value is
  temporary. The worst triangle beside the boundary grows with the
  clearance, and the value is small enough that a face which meshes
  with no clearance still does. The value nobody has to choose is 1/2,
  a node not laid where the boundary crosses its own cell, and that is
  where this constant goes: at 1/2 the worst triangle beside the
  boundary passes the headroom and faces refuse, so it waits on the
  bound for a boundary run, as `UNPROVED_HEADROOM` does.
- **termination:** `trimmed::MAX_GRID_RETRIES` decides when to stop and
  refuse, and never changes a mesh's shape.
- **work:** `trimmed::MAX_SPHERE_EDGE_CHORDS` (2¹⁶) is the chords the
  trimmed sphere's tightening may ask of one edge before it refuses
  typed. It keeps one face's CDT at about a second in release, and its
  measurement is stated where it is defined.
- **certificate resolution:** `geom_brep::patch_bound::RATIONAL_CERT_SPLITS`
  sets how tight the rational bound is.

The meters' sample densities (`tess-meter`'s `DEV_SAMPLES` and the test
falsifiers') measure a mesh and size nothing.
