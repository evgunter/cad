# mesh — the certified tessellator

**Every point of an emitted mesh lies within δ of the true surface**
(DESIGN `[tolerance.chordal]`: honestly δ + ε, plus rounding), and δ
bounds that distance and nothing else. A face whose triangles cannot be
certified refuses typed.

So δ does not bound volume. Two faces closer together than δ can be met
by one sheet, and a mesh within δ of every face of a thin body may
enclose nothing. `tessellate` returns that mesh, because it keeps the
promise. A reader that needs a solid's boundary asks for it
(`[mesh.boundary]`).

## Every triangle has a winding

`[mesh.winding]`

**Every triangle winds outward from its own face, by more than the
rounding of its own positions.** A normal computed from the stored
corners points the way the face does, and would not flip if each
coordinate moved by its evaluation rounding. That is all a triangle
promises: it may be thin, and small beside ε.

- **One definition**, in `mesh::validate`: the cross product exceeds
  `rounding_allowance` at the triangle's coordinate scale times its
  longest side.
- **Read where faces join the mesh**, for every triangle on every lane,
  a memo hit's too. A face with an unresolved triangle refuses, rather
  than return one whose winding rounding decides.
- **No ε is read.** The mesh stays a function of (body, δ). Whether a
  feature is large beside ε is a question about the body, and its
  validation's.
- **A public function re-derives it from outside**, beside
  `check_volume`. `check_mesh` stays combinatorial.

## A solid's mesh bounds a region

`[mesh.boundary]`

**A solid's mesh bounds a region when every edge is used as often one
way as the other, every point off the mesh winds 0 or 1 about it, and
along each triangle the mesh winds 1 just behind and 0 just in front.**
A point's winding is how many times the oriented mesh wraps it: material
is 1, outside is 0. This is what `topo` says of a solid, read on its
mesh.

- **A crossing fails, and a sheet counted twice.** Where two sheets
  cross, some point winds 2 or −1. The volume's sign says neither, so it
  is not read.
- **A touch does not fail.** Narrowing to a file's coordinates can bring
  two triangles together along a line or at a point, and an edge may
  carry more than two. The read is no stricter than the winding.
- **It is exact, on the coordinates a file holds.** It reads no ε and no
  body, and matches corners by coordinate, as a reader of the file will.
- **It is asked of each solid apart**, since solids of one body may
  touch or overlap.
- **Only a reader that needs it asks.** The viewer draws a mesh that
  crosses itself. The STL writers take only a mesh that passed, by type,
  and refuse naming δ and what failed. The refusal says that a finer δ
  may separate the faces, and no more.

## The sizing rule

`[mesh.sizing]`

**Make the mesh as coarse as possible without extra work.** Where
refining to exactly δ would be more work than refining slightly past it,
the lane refines slightly past it. It never does something extra to get
a less precise mesh on purpose. The work meant is chiefly that of
writing the code.

**The step is a first guess, and the certificate decides.** A chart's
lattice step comes from its cell bound, a closed form for how far a
triangle inside one cell can stray, pinned by a test beside the lane's
step function. But not every triangle is inside one cell, because a trim
or chord point can join nodes further off. So every triangle is held to
its certificate. Where one reads over δ, the lane adds a point there and
triangulates again, until its round budget ends. A body with a face
still over δ is read once more, with one chord more on each curved edge
of those faces, and then refuses.

From these two:

- **No safety factor.** A step is never shrunk "for margin": a cell's
  worst triangle lands at δ, or at the coarsest step of a discrete
  schedule.
- **A spline wall's step is what its own certificate charges there.** Its
  bound is read cell by cell, and one reading of what the certificate
  charges a band of rows sizes both the lattice and the chords beside it
  (`nurbs_cert::NurbsCellGrid::charged`). Where the bound is read is not a
  line of the lattice; only a crease is, since no certificate holds across
  one. A wall ruled to one point is charged for how far round that point a
  triangle reaches and nothing along a ruling, so its rulings are its edges
  (`trimmed.rs`, "The development"). *Not yet:* one with a hole or a notch, or
  whose point was cut away, takes the general net's step
  (`work/tesslane/a-spline-cone-with-a-hole-or-a-cut-apex-takes-the-general-lattice.md`).
  A wall that is one column or one row all over has no node, and spends δ
  whole along it (`nurbs_cert::NurbsCellGrid::shape`). *Not yet:*
  one laid on the chart that it is straight along
  (`work/tesslane/a-leaning-wall-one-column-wide-sizes-its-rows-on-half-of-delta.md`).
- **A lane that can prove its guess is never corrected says so**, in
  closed form, where that is cheap
  (`torus_grid_steps_meet_the_bound_with_equality` is the shape). Where
  there is no proof, nothing is owed and nothing is shrunk instead.
- **A count is the ceiling of a window over a step, with nothing
  added.** A window that is a whole number of steps is then counted by
  its last bit, and may differ by one piece between builds that differ
  by a rounding. Both keep the promise. A step solved from δ meets such
  a window only by coincidence. A constant would meet one by
  construction if it were a round fraction of a turn, so none is.
- **A constant that follows from a theorem is computed from it**, never
  typed in.

**Rim chords use the face's grid step.** The cell bound does not cover a
triangle on a chord point that the grid did not place. So a boundary
chord's image spans at most one lattice step on each chart axis of every
face it bounds (`chords::tighten`, certified per piece of the edge from
the image's speed), and the first guess is then rarely corrected. On a
spline wall that is the step of the rows of cells beside the chord.

- **The rims of a run divide the turn as one.**

  A rim of a face is an edge of its boundary that runs round the face's
  axis of revolution with the other coordinate fixed, and a run is the
  lattice faces joined through shared rims. If a lattice line fell
  inside a rim's chord, or one rim's chord point between another's, a
  triangle there could wind against its face. So one division, at the
  finest step anything in the run asks, serves every rim and lattice of
  it, and each rim's own ends are lines of it on every face. Lines too
  close for the winding read to tell apart are one line, standing at a
  rim's end where there is one. Nothing depends on the order of a visit.
  The means are `division.rs`'s.
- **No boundary point stands in the lens of a chord of its own face**,
  between the chord and its arc, on a plane, a cylinder of either kind or a cone. On a
  plane such a point is outside what the chords bound, so no
  triangulation of that boundary is the face's. On the other two its
  triangle with the chord winds against the face. The chord takes a
  point at its foot until no lens holds one. It names these three
  because they were measured: on a torus an earlier read found points
  far across faces that mesh right, and no other surface was read. The
  three conditions of the read are `lens.rs`'s.

**A spheroid's steps hold its own bound at both ends of a face's
latitudes.** A spheroid is a unit sphere stretched to the radii `a, a,
c`. In a cell `h_u` by `h_v` about latitude `v`, no point of a triangle
is further from the surface than `s·(P + cos²v·Q)`, where

- `P = 1 − cos(h_v/2)` is the meridian's part,
- `Q = tan²(h_u/2)/2` is the part round the axis, and
- `s = 1/√(cos²v/a² + sin²v/c²)` is the distance from the centre to the
  tangent plane there: `a` at the equator and `c` at a pole.

That is from mesh to surface, and does not say how far the surface is
from the mesh. Held to δ at two latitudes it holds at every one between:
`1/s²` is linear in `cos²v`, so `δ/s`, its root, is concave in it,
whichever radius is the greater. So the lane reads both ends of the face
and never which radius that is, and a pole's fan is held where the pole
is the most curved point. The proof is at `sizing::spheroid_grid_steps`.
*Not yet* as coarse as the bound allows
(`work/tesslane/a-spheroids-lattice-is-finer-than-its-own-bound-asks.md`):
no cell of a lattice is centred on the end that it is held at, and the
rows are as close at the equator as at the pole. At a
δ of a tenth of its lesser radius a 100:1 ball takes 3.9 times the
triangles of the best uniform lattice, and 1.5 times at a hundredth.

**The lattice keeps clear of the boundary.** A node is laid only where
the box `BOUNDARY_CLEARANCE` of a step each way meets no side or point
of the trim polygon, and no crease line but its own. Nothing is merged
or moved, and nothing asks whether two points are the same: near the
boundary, the boundary's own point serves. A triangle there reaches `1 +
BOUNDARY_CLEARANCE` steps, and the bound for it is a function of that
reach. Where the point that serves stands off a line that a rim's chord
point is on, a triangle between them can fold, and that rim then drops
its division point, if the piece left is still within bound
(`trimmed.rs`, "The clearance's means").

**A strip that a trim leaves past a cut has no say in the plane.** A spline
wall's lattice is laid in bands of rows that meet on cuts of its cell bound,
and the CDT's one plane is chosen from the bands' proportions. A trim that
ends just past a cut can leave a strip there whose height no bound asks for.
While its one
row is under `BOUNDARY_CLEARANCE` of the row step beside it, the strip is
meshed and certified as any band is, and the plane is chosen from the other
bands (`nurbs_cert::is_trim_strip`). Its nodes, which are on the cut, keep
the clearance of the band beside it, and not one of its own small height
(`nurbs_cert::BandSchedule::clearing_step`). Any other band counts: a
taller strip, and a thin one between two others. *Not yet*: a band beside
the strip whose rows the plane's choice raised gives a clearance as small
as those rows, and a triangle by the rim can still fold
(`work/tesslane/a-spline-wall-shorter-than-its-rims-sagitta-across-a-bound-line-folds.md`).

**A face past its chart's seam is meshed on the chart's net repeated.** A
closed chart is its knot rectangle repeated (`crates/geom-brep/README.md`,
C4), so where a face's boundary runs past a seam, the mesher reads the
net repeated over the laps it touches (`geom_brep::chart_over`), and the
bound over each lap is the chart's own. The seam between two laps is a
crease of that net, as nothing says that the wall is smooth across it, so
a boundary has a chord point where it crosses one. *Not yet*: a trim edge
close beside a crease can leave it no point inside
(`work/tesslane/a-trim-edge-close-beside-a-crease-leaves-it-no-mesh-point.md`).

**A wall may name the chart that it is laid on.** A lattice's two
directions are its chart's, and each pays for how the wall bends along it.
A thread's flank is straight, but along neither direction of its fit's
chart: a row there is a cut square to the axis, and it runs round the
thread. So a wall that a straight section sweeps along a screw is laid on
the chart `(u, v − σu)`, `σ` how far the section climbs for its width,
whose `u` runs along the line that was swept
(`geom::surfaces::screw_fit::StraightWall`). Everything the lane holds in
the chart is on that one, and two doors lead in and out of it
(`nurbs_cert::Lean`).

- **The bound is the screw's, in closed form, and covers its fit.** The
  mesh's points are the fit's, and the wall is the screw. The certificate
  is charged twice what the fit's own certificate says that the two are
  apart, so δ holds from the mesh to either.
- **No step is wider than the wall.** One past it buys no column fewer,
  and the error it is charged would come out of the other step.
- **It is triangulated as it is.** The CDT runs in the plane that shows the
  wall rolled flat, so of a cell's two diagonals it takes the shorter one
  in space. That plane squares no cell, so a cell is held to the aspect
  that `MAX_RESIDUAL_SQ` allows a band over the lattice metric, computed
  from it, which is under `ASPECT_CAP`.
- **Its neighbours need not lean.** An edge is chorded to the finer of
  what its two faces ask, each on its own chart.

At a tenth of a millimetre an M6 thread takes 1,420 triangles a turn, where
its fit's chart takes 26,000. **A wall that names no screw keeps its fit's
chart**, and so that count: one with a curved section, and any wall read
from a STEP file, which has no screw to state
(`crates/step-import/tests/a_screw_round_trips.rs`).

## Where a body touches itself

`[mesh.ties]`

**Mesh ids follow the body's cells, and positions follow its geometry.**
Every vertex id belongs to exactly one cell: a topology vertex, or the
interior of one edge's chord or of one face. A **tie** is where a body
touches itself through distinct entities, as tier 3′ admits on a record.
There the mesh holds distinct ids at one position. So every mesh edge is
a side of exactly two triangles, wound oppositely, and `check_mesh`
holds by construction.

- **Two edges never share a chord segment**, whatever their carriers and
  ends.
- **The edges of one tie are chorded alike**, so a face holding both
  reads a triangle's side from incidence and not from where two chains
  fall. Which edges form a tie is read from the body's records, never
  from a shared carrier or vertex pair: a circle cut at two vertices is
  two such arcs, and no tie. A vertex that a vertex–edge record rests on
  a straight edge is a point of that edge's chords, at the vertex's own
  position (`mesh`'s `rests`). *Not yet:* a vertex on a curved edge, and
  the two edges of an edge–edge record, which are chorded apart. A face that holds both and whose chains differ
  refuses `TieChainsApart`
  (`work/tesslane/a-ties-edges-are-chorded-alike-from-its-contact-records.md`).
- **`tessellate` takes a finished body** (`AtRestBody`), whose records
  name the ties and whose gate has passed. A failed census is therefore
  the mesher's defect.
- **An exporter writes the mesh.** A reader of an STL that welds by
  position sees a tie as an edge of four triangles. That is the body's
  geometry, and no exporter refuses it.

## The mesher's other constants

These are not sizing. The kind says what would be a reason to change
one.

| Kind | Constants |
|---|---|
| **structural** | `MAX_ANGULAR_TURNS` (9/64 of a turn): the widest piece of an angle, so that a closed rim has at least eight chords, chosen so that the turns bodies have lie furthest from a count's edge. `LINE_MERGE`, `LINE_RESOLUTION`: when two lines of a run are one, as a share of a step and as a number of rounding allowances, since each covers where the other fails. `MAX_COUNT` caps allocation: an axis's count, an edge's chords, and the points of a spline wall's lattice, read before they are made |
| **quality** | `ASPECT_CAP`: keeps the NURBS split from choosing long strips. A leaning wall's cells are held to `nurbs_cert::true_aspect` instead, `√8`, computed from `MAX_RESIDUAL_SQ` |
| **quality, and a debt** | `BOUNDARY_CLEARANCE` (1/16): its own value is 1/2, a node not laid where the boundary crosses its cell, and it goes there once the cost is measured. The rows laid on a cone face, which no bound asks for and which let its correction end in budget: without them about four such faces in ten refuse, and they go when a cone meshes without them |
| **termination** | `MAX_FOLD_ROUNDS`, `MAX_CORRECTION_ROUNDS`: budgets and not proofs. Spent, the face refuses. The first is twice the most rounds a face was measured to take (12, beside a sphere's pole), rounded up to a power of two |
| **work** | `MAX_PIECE_ASKS`: bounds the chord schedule's search, which past it is finer than need be |
| **certificate resolution** | `RATIONAL_CERT_SPLITS`: how tight the rational bound is |
