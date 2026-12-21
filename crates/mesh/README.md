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
  exceeds `validate::rounding_allowance` at its coordinate scale times its
  longest side. It lives in `mesh::validate`.
- **Read where faces join the mesh.** `tessellate` reads it for every
  triangle of every face, on every lane and for a memo hit too. A face
  with an unresolved triangle refuses typed, under its own variant,
  rather than returning a triangle whose winding its corners' rounding
  decides.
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

**Make the mesh as coarse as possible without extra work.** Each
chart's lattice step comes from the bound on a triangle inside one cell
of that lattice, the coarsest the bound allows at δ. The step chooses
how dense the mesh is. What holds a triangle within δ is its
certificate.

"Without extra work" means: where refining to exactly δ would be more
work than refining slightly past it, the lane refines slightly past
it. It never does something extra to get a less precise mesh on
purpose. The work meant is centrally the work of writing the code,
more than the work of running it.

- **The step is a first guess, and the certificate decides.** Each
  chart has a cell bound: a closed-form bound on the deviation of a
  triangle inside one cell of the lane's grid, pinned by a test next
  to the lane's step function. A triangle is not always inside one
  cell: a point the grid did not place (a trim or chord point) can
  join nodes further off. So every triangle is held to its
  certificate, and where one reads over δ the lane adds a point there
  and triangulates the face again. Today that is also one chord more
  on each curved edge of every face read over δ (on a rim of a run,
  the run's turn divided into one step more, for all its faces
  and rims together), all such faces in one pass, and one reading
  more; a face still over δ then refuses. It
  refuses typed when its round budget ends.
- **A lane that can prove its first guess is never corrected says
  so**, in closed form, pinned beside its step function. The shape to
  follow is `torus_grid_steps_meet_the_bound_with_equality`. Such a
  proof is worth writing where it is cheap. Where there is none,
  nothing is owed and nothing is shrunk in its place.
- **No safety factor.** A step is never shrunk "for margin". Where the
  step can be solved for exactly, a cell's worst triangle lands at δ. Where
  the schedule is discrete (a repeated halving, say), it lands at that
  schedule's coarsest step. ε and rounding sit outside this choice,
  exactly as the promise says ("honestly δ + ε").
- **A count is the ceiling of a window over a step, with nothing
  added.** No slack is added for rounding, and no ε is read. A window
  that is a whole number of steps is counted by its last bit, so two
  builds of one geometry whose stored spans differ by a rounding may
  differ there by one piece, and both keep the promise. A step solved from δ meets such a
  window only by coincidence. A constant that a window is compared
  with would meet one by construction if it were a round fraction of a
  turn, because a quarter, a half and a whole turn are the windows
  bodies have. So such a constant sits off the round fractions
  (`MAX_ANGULAR_TURNS`, below). A rim that a run divides, and the
  columns of each lattice of that run, are counted once, as the turn
  over the run's finest step (the rim-chord rule below), and not edge by
  edge or face by face.
- **Derived numbers are written as derived.** A constant that follows
  from a lane's theorem is computed from it, never typed in by hand.
  For example, the NURBS lane's `MAX_RESIDUAL_SQ` is its sliver theorem
  solved for the aspect.
- **Rim chords use the face's grid step.** A rim chord point that the
  grid did not place creates triangles the cell bound does not
  cover. So a lane chords its rims at its own grid step, and its
  first guess is then rarely corrected there. The chord pass states this once
  (`chords::tighten`): each boundary chord's image, on each face of the
  edge that reads a lattice, spans at most one lattice step on each
  chart axis, certified per piece of the edge from the image's speed
  bound over that piece. The pieces are a dyadic partition of the
  edge, each at its own count and never more chords in all than its
  roots at one count each: the whole edge, or each sub-arc between its
  crease joints, whose carrier share is `n/m` of the edge's `n`
  (`schedule.rs`), so a boundary is chorded finely only where its
  image is fast. The image is the face's stored row, whose speed is
  `geom_brep::Pcurve::speed_bound`. A rim that a run divides is
  chorded as the next paragraph says, at a step no coarser than this
  schedule's, and not by this schedule.
  A rim of a face is an edge of its boundary, of nonzero length, that
  runs round the face's axis of revolution: its curve on the face's
  chart holds the other coordinate fixed while the angle about that axis
  runs. A pole or an apex is not one. The rims of a face that lays a
  lattice, and that lattice, divide the turn about its axis as one: no
  line of the lattice falls inside a rim chord's span, and no chord
  point of a rim stands strictly between two neighbouring lines or
  inside another rim's chord span, where a triangle can be wound
  against the face (and see the clearance, below).
  Today's means: the run's rims are divided once, at the finest step
  anything in its run asks, rims and lattices alike (a run being the
  lattice faces joined through shared rims), and every face of the run
  reads that one division in its own chart; each rim takes the
  division's points inside its arc, together with its own ends; a rim's
  end is a line of the lattice on every face of its run, and every rim
  of the run takes a chord point there; a rim that a floor holds to more
  chords than the division gives it (a loop is chorded to at least three
  points, and two edges between the same two vertices to two chords
  each) takes them on its own arc, and they are lines as its ends are;
  lines of the run within `LINE_MERGE` times the division's step of
  one of them, or that the fold read (the read of `[mesh.winding]`) cannot
  resolve apart from it, are one line: where one of them is a rim's
  end the line stands at that end, and a division point that close to
  it is not laid; where both are ends the line stands at the lesser of
  them in the division's angle, on every face of the run; a rim that
  owns one of them keeps that end as its chord point and takes none at
  the line, and a rim that owns neither takes the line's; a division
  point that the clearance's means (below) does not lay is laid on no
  rim and no face of the run, the rim's end serving; and the lattice's
  columns are those lines. Nothing in the division depends
  on the order faces or rims are visited. The lens cut (next) is
  applied after the division, and a point it adds to a rim is a line
  as the rim's ends are. Along the chart's other axis nothing is
  divided: an edge that holds the angle fixed keeps its own chords,
  and the lattice its own rows. A face with no such rim keeps its
  lattice's own columns.
  On a plane, cylinder or cone face no boundary point stands in the
  lens of a chord of the same face, between the chord and its arc.
  Where one does, the chord takes a point at its foot, until none
  stands in a lens. The read is in space, and today's means is three
  conditions (`lens`): the triangle of the chord and the point is wound
  against the face, by the one fold read; the point of the chord's arc
  nearest it, its foot, is strictly inside the arc; and the point is
  within the chord's sagitta of its foot, to rounding. Every point of the
  closed lens meets the last; on a curved face the first two do not
  imply it, since a triangle long beside the curvature reads folded at
  its far corner. On a plane such
  a point lies outside what the face's chords bound, though the face
  holds it: the chorded boundary crosses itself, or its loops no
  longer nest as the face's do, and no triangulation of that boundary
  is the face's. On a cylinder or cone the chord leaves the surface,
  and its triangle with such a point is wound against the face even
  where the unrolled boundary does not cross. The rule names these
  three surfaces on a measurement (`lens::reads` is its one list):
  `lens::tests::the_lens_finds_no_point_on_faces_that_mesh_right`
  holds bodies on which a weaker read finds a point and the three
  conditions find none, among them an oblique rim's chord against a
  point across its curved face. On torus faces, counted at five
  pieces a turn by an earlier read without the sagitta's condition,
  points are found far across faces that mesh right, and no other
  surface was read. Every face is read against the same chords and
  the cuts of a round are applied together, so no order of edges is
  read.
- **The lattice keeps clear of the boundary.** The relation between a
  face's boundary and its lattice runs both ways (and round the axis
  its rims run round, the two divide the turn as one, above). A
  boundary chord spans at most one lattice step (the rim-chord rule
  above). A lattice node is laid only where the box
  `BOUNDARY_CLEARANCE` of its own step (on a divided axis, the
  division's) each way, per chart axis, meets no side or point of the
  trim polygon and no crease line but one it is laid on as that
  crease's own point.
  Nothing is merged or moved, and nothing asks whether two points are
  the same: a node near the boundary is not laid, and the boundary
  point already there serves. A triangle that joins the boundary to a
  node then reaches `1 + BOUNDARY_CLEARANCE` steps, and the bound for a
  boundary run is a function of that reach. Where the node not laid
  stands on a line that a rim's chord point also stands on, the
  boundary point that serves stands off that line, and a triangle joining it to a
  point on that line can be wound against the face. Today's means:
  where the first attempt, with every division point laid, holds such
  a triangle, and that rim's end can take the division point's place
  (the serving point's edge meets that rim without crossing the line,
  and the piece left stays within the sizing's bound on a rim piece),
  that division point is not laid; elsewhere the line stands, and a
  fold there is corrected or refused as any other. Where a division
  point is not laid, the reach there is the piece left, which the same
  condition holds within the sizing's bound. Today's means for a run
  that holds a face read again over δ (the re-read above): that bound
  is the rim's own count of pieces a turn, one chord finer.

## Where a body touches itself

`[mesh.ties]`

**Mesh ids follow the body's cells, and positions follow its
geometry.** Every mesh vertex id belongs to exactly one cell of the
body: a topology vertex, the interior of one edge's chord, or the
interior of one face. A **tie** is where the body touches itself
through distinct entities, as tier 3′ admits on a contact record. At
a tie the mesh holds distinct ids at one position and never one shared
id. So every mesh edge lies in one cell and is a side of exactly two
triangles, wound oppositely, and `check_mesh` holds by construction.

- **Two edges never share a chord segment.** Edges that share both end
  vertices are chorded to distinct ids, whatever their carriers.
- **The edges of one tie are chorded alike**, so a face that holds both
  edges reads each triangle's side from incidence, never from where
  two chains happen to fall. Which edges form a tie is read from the
  body's edge–edge contact records, never from a shared carrier or
  vertex pair: a circle cut at two vertices is two arcs on one carrier
  between one vertex pair, and they are not a tie.
- **`tessellate` takes the finished body** (`AtRestBody`), whose
  records name the ties and whose gate has passed. The cross-face
  census therefore asks what `check_mesh` asks, in every build, and a
  failure is the mesher's defect.
- **An exporter writes the mesh.** STL carries positions only, so a
  reader that welds by position sees a tie as an edge of four
  triangles. That is the body's own geometry, and no exporter refuses
  it.

## The mesher's other constants

These are not sizing, and each says which kind it is where it is
defined:
- **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an
  angular window, in turns: 9/64, derived from `PIECES_PER_TURN`
  (N = 8) as (N + 1)/N². So a closed rim, however its edges divide
  it, is a polygon of at least eight chords, and a vertex seen at both
  ends of a period has lattice lines between its copies. Among the
  widths that keep a whole turn at eight pieces, it is the one that
  puts every whole eighth of a turn furthest from a count's edge, 1/9
  of a piece. It is applied once, in `sizing::turn_step`, the lesser
  of a theorem's step and that fraction of a turn. An edge's carrier
  counts its chords over that width (`sizing::turn_count`). A face's
  row answers it as the width on an angle's axis
  (`AnalyticRow::width`): the lattice counts its columns and rows over
  it (`AnalyticRow::axis_count`), a chord schedule's pieces take their
  width from it, and a cone's rows are laid from it. A run's division
  is capped by the same width, once for all the rims and lattices it
  divides. A step function returns its theorem's step and nothing
  else.
  `MAX_COUNT` caps allocation.
- **structural:** `LINE_MERGE` (2⁻²⁰) and `LINE_RESOLUTION` (2¹⁰)
  say when two lines of a run's division are one line (the rim-chord
  rule above): within `LINE_MERGE` times the division's step of one
  of them, or within `LINE_RESOLUTION` times the fold read's rounding
  allowance (`validate::rounding_allowance`) of it, in space. Both apply
  to a division point beside a line that cannot be dropped and to two
  such lines alike, and neither reads ε. They are two because each
  covers where the other fails. Where an edge meets a rim's end at a
  shallow angle, two lines any fixed number of allowances apart can
  still make a triangle the read cannot resolve, and the fraction of
  a step, which at ordinary scale is many more allowances than that,
  merges them. On a small rim far from the origin that fraction of a
  step is itself inside the read's rounding, and the allowances, a
  length, merge them there. Measured: the fold read fails to resolve
  two chord points 1.5 allowances apart and resolves them at 2, at
  every tube radius and scale tried. No row re-takes that window: it was
  measured on bodies with the merge off, and the mesher holds no switch
  to turn its merge off, so a row would need code kept for the row. The
  read's own threshold, a height against one allowance, is pinned
  beside it (`validate::tests::a_winding_is_resolved_above_eight_epsilons_of_its_coordinate_scale`). `LINE_MERGE` sits between
  two bounds: above it, a merged end must not stand so far off its
  line that a thin tube folds (a tube thinner than about that fraction
  of its ring; computed for a torus, not measured); below it, the
  merge must clear the measured window. `LINE_RESOLUTION` sits
  likewise between clearing that window, with room for an edge
  meeting the end at a shallow angle, and the thinness of face that an
  end standing off its line by that length could fold. Each value is
  a power of two picked inside its two bounds, not derived. What the
  fold read's arithmetic gives is conditional: a short side resolves
  when its length times the sine of its angle to the third corner
  clears a small multiple of the allowance, and no bound on that angle
  exists, so a body past both constants can still refuse typed. A merge moves no point
  of the body: every rim keeps its own end as its chord point, and the
  merge decides only where the lattice's lines stand.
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
  where this constant goes. At 1/2 the worst triangle beside the
  boundary is larger and more certificates add a point; what that
  costs is not measured, and the constant moves when it is. When it
  moves, the rule for a line that has lost a node to it (above) is
  re-measured with it.
- **quality, and a debt:** the rows a cone face's lattice lays
  (`chart_table::AnalyticRow::lattice_rows`, graded by
  `trimmed::reach_graded` at `GAP_TURNS`). They are not sizing: a
  cone's cell bound reads no extent along a ruling, and the rows move
  no bound. They shape the triangulation so that the correction ends
  inside its budget. Measured without them: about four such faces in
  ten refuse typed with a round budget spent, and of the rest those
  through or near the apex mesh at a small share of the triangles.
  They go when a cone face meshes without them.
- **termination:** `trimmed::MAX_FOLD_ROUNDS` (32) decides when the
  fold's cure stops and the face refuses, and never changes a mesh's
  shape. It is the most rounds a face that meshes was measured to take
  (12, beside a sphere's pole) twice over, rounded up to a power of
  two.
- **termination:** `correction::MAX_CORRECTION_ROUNDS` (6) is the rounds a
  face's triangles read over δ may add points before it refuses typed.
  It is a budget, not a proof:
  nothing bounds the rounds a face needs. Measured, and held by no
  row: no natural face of the suites came near it (the table is in
  PR 7615's body; `correction::MAX_CORRECTION_ROUNDS` says what a
  forced first guess takes).
- **work:** `schedule::MAX_PIECE_ASKS` (2¹²) bounds the pieces one
  edge's chord schedule search asks. The search cuts the piece of
  greatest count first, so past the bound every piece not yet cut keeps
  its own count, none asking more than the last piece cut, and the
  schedule still keeps the rim-chord rule.
- **certificate resolution:** `geom_brep::patch_bound::RATIONAL_CERT_SPLITS`
  sets how tight the rational bound is.

The meters' sample densities (`tess-meter`'s `DEV_SAMPLES` and the test
falsifiers') measure a mesh and size nothing.
