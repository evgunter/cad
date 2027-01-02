# `sweep` — solids from profiles, and the edge blends

`sweep` turns a `profile::ValidatedProfile` into a closed solid, and
blends the edges of one. The sweeps are extrude, revolve, loft, station
sweep and path sweep, all driving `topo`'s certified Euler operators
over one shared lowering. The blends are the constant-radius fillet and
the equal-setback chamfer: one battery of checks before any surface is
made, one surgery that carves the band in place, one birth record per
entity. A wall is exact where the kernel has the surface, and otherwise a
fit certified within ε of it.

The six predicates of the battery are CURVED-DESIGN C8, in
`crates/geom-brep/README.md`, and the fillet's table of arms is
`src/blend/arms.rs`. What is not built is registered in
`docs/KERNEL-VERBS.md`.

## Where in the code

| Concern | Module |
|---|---|
| Extrude: translational sweep along the sketch normal, or leaning off it, by a slide of its far end (`Extrusion::Distance`) or along any vector out of the sketch plane (`Extrusion::Vector`); caps, walls, hole rings, rim upgrades | `crates/sweep/src/extrude.rs` |
| Revolve: axis and angle conventions, partial wedge and full ring, seam meridians, the `tube_along_arc` torus door, a path sweep's turn leg | `crates/sweep/src/revolve/` (`mod.rs`, `axis.rs`, `partial.rs`, `full.rs`, `leg.rs`, `surfaces.rs`, `upgrade.rs`, `tube.rs`) |
| The exact path sweep: a profile carried along a planar chain of line and turn legs, one body of extrude and revolve walls | `crates/sweep/src/path_sweep.rs` |
| Loft and station sweep bodies (`sweep_body`): extrude's topology over NURBS walls, slab by slab at v-degree 1 | `crates/sweep/src/loft.rs` (`loft_body`, `loft_profiles`, `sweep_body`), `crates/sweep/src/skin.rs` (`body_walls`) |
| The screw sweep: a section moved along a screw, its three stances, whether two turns meet, the walls' assembly (the fit, its certificate and what is read off the section are `crates/geom/src/surfaces/screw_fit.rs`) | `crates/sweep/src/screw.rs` |
| Surfaces skinned through placed sections, and the frames carried along a curve that place them | `crates/sweep/src/skin.rs` |
| The lowering every profile sweep shares: traversal order, carriers, cosurface decisions, the start lamina, the wall builder, the strut, joint and cap-rim descriptions | `crates/sweep/src/swept.rs` |
| The two blend doors, one per verb; each attaches its `BlendKind` once | `crates/sweep/src/fillet.rs`, `crates/sweep/src/chamfer.rs` |
| Shared blend vocabulary: `BlendKind`, `BlendRefusal`, `BlendError`, `UnbuiltEnd`, `OddEdge`, recourse sentences | `crates/sweep/src/blend/mod.rs` |
| Validity battery, per-verb predicate gating, arm dispatch (`classify_arm`), `is_seam_vertex`, the verdict (`BatteryVerdict`) | `crates/sweep/src/blend/battery.rs` |
| An edge that no arm covers, judged by the blend it grows into (`Ungrown`): the run of requested edges it is grown with, and what refuses first | `crates/sweep/src/blend/grown.rs` |
| The chain model: `Link`, `Chain`, `Junction`, `ChainClosure`; the walk into chains (`walk_chains`) and the break at turns | `crates/sweep/src/blend/chain.rs` |
| The trihedron two edges make at a vertex (`Trihedron`), read seeded by two links or about its third edge, and why a reading fails (`Misread`) | `crates/sweep/src/blend/trihedron.rs` |
| The band-end model predicate 6 hands the plans: the per-end verdict (`BandEnd`), `EndSection`, `Turn`, `TurnMeet`, `TurnRunOut`, `Overrun`, the mixed corner (`MixedVertex`) | `crates/sweep/src/blend/band_end.rs` |
| The seam of two bands at a turn, a round rim among them: the rims' offsets and where they cross, the conic, the fit | `crates/sweep/src/blend/seam.rs` |
| Analytic arms: sheet derivation, `BlendArm`, chamfer strip and frustum, corner ball | `crates/sweep/src/blend/arms.rs` |
| Admission tokens (holding the value is the fact) | `crates/sweep/src/blend/admit.rs` |
| Assembly front doors, `Blended` result type, octant charts | `crates/sweep/src/blend/build.rs` |
| In-place composition surgery: the door, the plans, the ring check, the description pass, the one `kef` door; the closed-rim walks (ladder rims, annulus rims across seams, mixed rims) | `crates/sweep/src/blend/surgery.rs` |
| Predicate 2's reach: every band against every face of its solid that is not a support of its chain, in any shell, and a band that adds material against the body's other solids, before any mutation; the exact reading of a flat face there | `crates/sweep/src/blend/reach.rs`, `crates/sweep/src/blend/reach/beside.rs` |
| The carve that takes a feature wholly inside a straight band's material, removed or filled: the grouping into features, and the walk that removes one | `crates/sweep/src/blend/consume.rs` |
| The open bands: the plane–plane band with its trihedral corners, the ruled band with its transverse cut-off | `crates/sweep/src/blend/open/planar.rs`, `crates/sweep/src/blend/open/ruled.rs` |
| A junction between links on different supports: its feet and section, or its crossing of a cut (`carry_through`, the annulus's crossing too), the mate split, the retiring `kev` and its records, for the closed mixed rim and the open band alike | `crates/sweep/src/blend/junction.rs` |
| Birth records (`BlendNaming`) the document layer turns into names | `crates/sweep/src/blend/naming.rs` |
| What each carve cuts off its supports and side edges, for the carry of the body's touches | `crates/sweep/src/blend/cut_parts.rs` |

## Conventions every sweep keeps

- **A sweep's carriers come from its frames.** A cap is its station's
  frame: that normal, signed by the profile's winding, that origin moved
  by the sweep, that first axis. A wall, a rim and a strut each turn a
  direction the sketch holds. No sweep fits a plane to vertices it
  placed, or divides the difference of two of them by its own length
  (DESIGN `[intent.stored]`, `[scalars]`).
- **A full revolve sweeps every wall in one band.** A curved wall's
  meridian is its seam, a wrap edge, whose tip is the pole or apex where
  the wall reaches the axis. So the smallest sphere is one face, one
  edge and two vertices. A plane wall is one face with no meridian, a
  disc's centre being no vertex.
- **Each region of the profile sweeps a solid of its own**, all in one
  body, listed in the order the regions are written in. Regions are
  decided apart in the sketch, and a sweep keeps them apart: an extrude
  because it carries the plane rigidly, a revolve because the profile
  stands on one side of its axis. A path sweep carries the plane rigidly
  too, which keeps them apart at each station and not between two legs:
  where a path comes back over itself, one region's solid can run through
  another's, as it can through itself
  ([nothing refuses it yet](../../work/lathe/self-overlapping-spines-build-and-validate.md)).
  Nothing about one region's solid depends on the others. An island in a
  hole is a solid standing in the tunnel or the cavity that the hole
  sweeps (DESIGN `[topology.conventions]`).
- **Where a hole goes follows from the sweep.** An extrude's holes, a
  path sweep's and a partial revolve's run from cap to cap, so they are
  tunnels in their region's one shell. A full revolve has no caps, so its
  holes and the gaps between a region's axis runs are cavities, a shell
  each.

## Walls: one per run

**Extrude, revolve and the path sweep build one wall per run, so they
make no edge that a merge would have to undo.** (A loft pairs its
sections by segment, below.) A *run* is a maximal chain of adjacent
profile pieces on one carrier, by the joint verdict of profile
validation, however the author wrote them.

- **A station inside a run has no entity in the body.** The cap has one
  edge for the run, and a partial revolve one axis edge for a run that
  lies on the axis. The station stays in the profile, where it has a
  name.
- **A run that is a whole closed loop of several pieces keeps its
  authored cuts.** They are cuts the author wrote and no merge removes
  (DESIGN `[topology.conventions]`).
- **In extrude and revolve, a one-piece closed loop is one wall**, its
  strut (the edge a profile vertex sweeps) the wrap edge. A full
  revolve's torus is one face closed both ways.
- **A half turn's two caps are one plane** facing one way, so the
  revolve ends by merging a region's into one cap where they meet along
  the axis.

### How a loft ends

**Each end of a loft is an outline, closed by a flat cap, or a point, which
closes the walls by itself. Between its ends a loft runs through outlines
only.** A loft is a family of closed curves joined point to point, and its
body is what the walls enclose once the two ends are closed. A curve that has
shrunk to a point is closed already. So a point is a fact about an end: it is
no section of the loft, no profile and no operation of its own.

- **The match says nothing of it.** The match pairs the points of outlines,
  and a point has none to pair: every strut that reaches that end runs on to
  it. So an outline and a point have one loft, whichever match is written.
- **Its walls are the walls that any loft has** ("What a loft's wall is"),
  with `P_k(u)` the one point for every `u`. At v-degree 1 the slab beside the
  point is the cone over the outline: a side gives a flat triangle, an arc a
  piece of a cone. That slab never crosses itself, whatever the outline and
  wherever the point stands off its plane. The point is sharp at every
  degree. A rounded nose is a condition on how the walls leave an end, and
  that would be written on the end too.
- **It is placed as a later section is**, by a station from the first
  outline, so dimensions and formulas move it and no mate does. It is held to
  the order of the stack like any section: in the plane of the outline beside
  it, or on the wrong side of it, the loft refuses.
- **The body has one vertex there and no cap or rims.** The vertex is named
  by its end of the loft, as a cap is. An edit from an outline to a point
  drops the names of the cap and its rims, and nothing takes their place in a
  selection.
- **Two solids that touch at a point are not one loft.** So a point between
  two outlines can't be written. An outline with a hole beside a point does
  have a meaning, its two walls touching at the one point, and refuses as
  not built.

*Not yet:* an end that is a point
(`work/loftmatch/a-loft-cannot-end-at-a-point.md`).

### A loft's correspondence is written on the loft

**Which point of one section joins which point of the next is
information the sections do not hold.** So the loft states it, as its
**match**, and the kernel never supplies one. A match is stored as a
rule, so it follows an edit to a profile. It yields the loft's
**struts**, each a seam through one point of every section, and on to an
end that is a point, and one wall runs between consecutive struts. Every vertex of every section lies on
one. A match that does not decide the walls refuses, naming the sections
and a match that would build. Loops pair outer to outer and holes in
written order, and different hole counts refuse. A section of several
regions refuses (`ProfileRefusal::SeveralRegions`), since nothing says
which region of one section goes with which of the next. The station
sweep (`sweep_body`) refuses one too. That is a limit and no ambiguity,
since each region of its one profile goes with itself. *Not yet*:
[a station sweep of several regions](../../work/newverbs/a-station-sweep-builds-one-region-of-several.md).

Today's means are three matches.
- `in_order`: strut k passes through vertex k of every loop, counted
  from each loop's written start (Ev, PR 3102), so a written start
  carries a twist. It needs the same number of vertices on every
  section, and at least one.
- `wrap`: two points correspond where one plane touches both sections
  with both on one side of it. For sections in parallel planes these are
  the points where the two outlines face the same way. So a straight
  side meets a point or a parallel side, and a corner fans over the
  stretch of the other outline that faces its range of directions.
  Between two sections the body is their convex hull, and every wall is
  developable. It reads no written start and no centre. It needs convex
  outlines, it refuses where the band does not decide whether two sides
  are parallel, and today it refuses sections in planes that are not
  parallel.
- `struts`: the author's own list. Each end is a vertex, a station, or a
  side and a fraction along it by arc length.

A strut's end within a side cuts the section's own curve there, so the
rims of the walls on both sides of it are pieces of that curve and not
approximations of it. A list of struts is a set: its order moves nothing.

*Not yet:* `wrap` over sections in planes that are not parallel
(`work/loftmatch/a-wrapped-loft-needs-walls-whose-rim-is-one-point.md`). A station
counts as a vertex
(`work/lathe/loft-corresponds-sections-by-segment-not-by-run.md`), and so
does each joint of the two arcs that a `circle` is drawn as
(`work/profile/circle-lowers-to-one-segment.md`).

### What `wrap` decides

**One set of directions cuts every section.** The sections are walked
together by the direction their outlines face, and a direction has one
point on each, so a strut runs through all of them. There is a strut at
every direction that a straight side faces, or that an arc starts or ends
at: two of them where a side faces so, one from each of its ends.

- **The match does not change under another written start, a mirror, or
  another order of the sections.** Whatever is taken for one thing (a
  direction, a point of an arc, a vertex along a run) is read against all
  that it could be one with, round the whole turn. All that are one have to
  agree with each other, and be decidedly apart from the rest, or the match
  refuses and names two.
- **Two pieces face one way where, by their own size, the angle between
  them is within the band.** For two straight sides that is the shorter's
  length times the sine between them, and for an arc's end the radius times
  the sine, the larger of two arcs'. Just past the band two sides are two
  triangles, and the finish reads the crease between them like any edge's.
- **Where several pieces that face one way are not quite parallel, the
  strut is where the sections face as their mean does**, each weighed by
  its length or radius. On an arc of radius `R` in another section that
  can be far along the arc from the point that faces as one of them does,
  `R·sin θ` for two small sides an angle `θ` apart, but the wall leaves the
  surface that touches both by `R·sin²θ/2` alone. That is decided against
  the band, and past it or in it the match refuses.
- **A vertex part way along a straight run goes to the point as far along
  a run parallel to it**, by parts of the whole length, or to the vertex
  there. The rule allows any point of that run, and the wall is flat
  whichever is taken, so the body is the same.
- **A hole wraps to the hole of its number.** At v-degree 1 a slice of the
  loft is a blend of its two sections, so a hole stays inside the outer
  loop, as it is on both. Two holes can still meet by changing places.
  They keep clear across a slab exactly where one direction parts them on
  both of its sections, and otherwise the match refuses `HolesCross`, or
  `HolesUndecided` in the band. *Not yet:* the same at v-degree 2 or more,
  where a slice is no such blend and nothing checks the holes or the outer
  loop, and any check under `in_order` or `struts`
  (`work/lathe/self-overlapping-spines-build-and-validate.md`).

### A wall that comes to a corner

**Two consecutive struts may share a point of a section, and the wall
between them then has that corner for its rim there.** From a straight
side it is a flat triangle, and from an arc a piece of an oblique cone
with its apex at the corner. Both are the ruled wall that any two
sections have, with one row of its net a single stored point, so the
apex is a chart singularity at a vertex and the other rim is the
section's own curve. The corner's row carries the side's own weights, so
the wall is `(1 − v)·apex + v·side(u)` however the arc is written. Any
number of such walls may meet at one vertex, on either section.

- **The struts are ordered by the sections where they are apart.** A
  section says nothing of the order of the struts that share its point,
  so the walls are those of the one order that takes every section round
  once. Where two orders do, the match refuses `WallsUndecided`. One order
  is left once every strut has a point of its own on one section and no
  section holds them all at one.
- **Two struts that join the same points across a slab are one edge
  there**, with no wall between, and part in the next slab. Two that do so
  in every slab are one strut written twice. The two vertices name the
  edge. Where an end lies part way along a side, the edge is named by its
  strut, so two struts of an author's list refuse `StrutsShareASlab` there,
  and two of `wrap` have the one direction that names them both.
- **Only at v-degree 1**, where each slab is ruled between its two
  sections. *Not yet:* a higher degree
  (`work/loftmatch/a-wrapped-loft-needs-walls-whose-rim-is-one-point.md`).
  It refuses `CornerRimDegree`. The wall meant is known, since a corner is
  one point at every `u` ("What a loft's wall is"), but the kernel
  interpolates weighted control points, and a corner has no weights of
  its own.
- **A wall flat in its section refuses** (`CornerRimFlat`): it runs from
  a side to a point that is one end of that side.

*Not yet:* **nothing checks that a loft's walls keep clear of each
other** (`work/lathe/self-overlapping-spines-build-and-validate.md`).
Struts that run ahead on one section before the other can build a body
that crosses itself, and nothing says so. Any loft can do this, and these
walls meet it more often: a triangle has no twisted seam, so the refusal
that stops many crossed four-sided walls never fires.

### A seam that turns

**An edge of a loft ends where the corner along it turns from convex to
concave and its two faces lie flat** (DESIGN `[topology.conventions]`).
So a strut can be two edges or more, with a vertex between each two, and
so can a wall's rim on a cap or on an interior section. The loft states
each edge whole and hands it to the one operation that cuts
(`topo::construction::Construct::part_at_changes`), whose answer, an
`EdgeRun`, is what `Lofted` holds for every strut, joint and rim. Each
piece is then stated as the whole edge was.

**Where the faces do not lie flat there the loft refuses**
(`MatchError::WallsFold`). At v-degree 1 a wall leaves its strut in a
blend of the ways its two rims run there, so between two walls the cause
is the match, a side joined to one that runs opposite to it: the walls
fold through each other, or at the boundary of that a wall pinches to
nothing. The refusal names the two sections and those two sides. Through a
cap the cause is how the section is tilted, and the refusal says so.

**A match that the refusal offers is one that builds.** For a match in
order it offers the same order counted from another vertex. Each that
could stand is built over all the sections, and finished, and the first
that does is named; where none does, none is.

**Beside a vertex, an edge is left whole with its class open only where
nothing there is larger than the band.** Two lengths say so, and either is
enough. One is how far the stretch lasts: what lies within ε of the
vertex, measured along the edge, is the vertex's and not the edge's
(`crates/geom-brep/README.md`, C7), so a turn there is no turn of the
edge, however the walls stand. The other is how far apart the walls are:
a wall that comes to a point is as narrow as one likes beside it, so the
reading goes on toward the vertex until the corner's sign is told or the
walls are within the band of each other. Past both, a fold that is told is
refused, and a turn whose kind is not told refuses as undecided
(`LoftError::TurnUndecided`), but where the wall is decided to lie within
the band of the edge all the way to its point. A flat turn is cut where the
last piece is then a crease by itself. Today, with the lean the sine
between the two walls at the point: a fold is told from a lean of about
ten times ε, under which the walls pass each other by half the lean
squared, and a flat turn is cut from a lean of about a thousand.

**Between its vertices an edge is read on wherever a turn may be hidden**,
however close two turns are, until each is found or the same two lengths
say that there is none. What is within the band by neither, and cannot be
told, refuses as undecided. `WedgeWalk::changes`
(`crates/geom-brep/src/edge_wedge/change.rs`) states the rule. Today a
stretch may hide a turn where the Bernstein coefficients of the walls' sine
that may pass the band change sign more often than the crossings beside it
say.

**Which edges can turn follows from the match.** A seam turns where the
two ways its walls leave it, read level, change sides going up.
- Under `in_order` and `struts` a strut may join points where the two
  sections run different ways, a slanted strut that ends part way along a
  side among them, so its seam can turn.
- Under `wrap` no seam does. The sections face one way wherever a strut
  meets them, so each wall leaves the strut the same way all the way up,
  and the corner between two walls keeps the side it has. A joint within a
  wall is smooth for the same reason.
- An interior section's side can turn under every match: the slab below
  and the slab above lean by amounts of their own, which vary along it. So
  three circles wrapped, the middle one aside, have a vertex on two sides
  of it.

### What a loft's wall is

**A wall interpolates the points that correspond, and nothing else about
the sections moves it.** With `P_k(u)` the point of section `k` that the
match puts at `u`, and `L_k(v)` the interpolation's basis along the loft,
the wall is `Σ L_k(v) · P_k(u)`. A section's control points, weights and
joints between pieces are how the kernel writes its curve and not part of
the shape, so they change no point of the body ([intrinsic.contingent]). So
a wall is smooth around the section wherever every section is, at one speed
on both sides, as an arc is all along.

**The kernel holds that surface exactly wherever it can read the exact
form, and only past that a fit certified to lie within ε of it.** The exact
form is one rational surface: every section is brought to one common
weight, which moves none of its points. Its degree around the section grows
with the sections whose arcs differ in angle, today by two for each, one
more where the arc is wide enough to be written in pieces, and one more
where a straight side of one section meets an arc of another. Past the
degree at which every reader of the finish and of a Boolean meets its own
target (`skin::EXACT_WALL_DEGREE`, today 7), the wall is an `Approx` surface: it holds the sections as what it
approximates, passes through each strut exactly, and its cap rims lie
within the certified bound of the sections' curves.

- The choice reads the sections alone, and never ε, a time or the next
  operation. The degree is today's means and rises with the readers;
  raising it moves a wall by at most the fit's bound.
- **A body is not refused for the form of a wall where the other form would
  build it with room to spare.** Both forms are within ε of one surface, so
  what can differ is where a reader runs out of work. Near the budget either
  form may be the one that refuses. Today's means is a set of lofts at and
  about the limit, each built, cut and measured in both forms: where the
  form that the rule picks runs out, the other must not end well inside its
  budget.

**Up to the limit, whether two arcs have one angle is economy and not a
decision.** Taking equal angles for different ones gives the same surface at a
higher degree. So they are one only where their weights are the same value,
with no tolerance, in the value and in every derivative or symbol beside it.

**Past the limit, a rounding in an angle must not change the wall.** Two
sections often compute one angle apart by its last bits, and that alone can
take a loft past the limit. So the first fit tried is the least one
(`skin::one_weight_within`): a section whose arc is nearly a neighbour's is
written over the neighbour's weight, as the neighbour's arc turned and scaled
onto its own chord, so that its two ends stay where they are. The wall is then
off its definition by at most `Σ sup|L_k| · e_k`, where `e_k` bounds how far
section `k`'s curve moved. It is taken only where that sum is at most half of
ε. **What it adds up to:** the wall lies within ε/2 of the exact one, and each
rim within ε of its section's own arc. The rim's certificate measures the
finished row against the arc, so the half is inside that ε and not beside it.

**The one step there is** stands where that sum passes half of ε: about where
two arcs stand ε/2 apart, less where a section reaches far along the loft.
Beyond it they are two angles, and a loft past the limit has another wall
until the general fit lands.

**Over a box** that leaves open how many angles there are, and with it which
side of the limit the loft is on, the loft refuses as undecided
(`SkinError::WallFormUndecided`). A narrower box settles it, or one symbol for
the angles that are one.

*Not yet*:

- There is no fit, nor the set of lofts that holds the limit to its rule
  (`work/lathe/the-fitted-wall-of-a-loft-past-the-readers-degree.md`). Past the
  limit a wall interpolates the sections' *weighted* control points, which is
  another surface between them: a wide arc whose angle changes creases there,
  and the loft refuses.
- The least fit above is a plain spline surface, not an `Approx` that holds
  its sections (the same row).
- Past the limit one loft has two surfaces at two scalars. Where a weight
  carries a derivative or a symbol, a neighbour's would carry another, so there
  the wall is the exact one, at the degree it takes. The two lie within ε/2 of
  each other. Past degree 56, where products stop being exact, there is none,
  and the loft refuses (`SkinError::WallAnglesPastExact`; the same row).
- An arc's parameter is still that of the pieces that it is written in, and
  not one for every angle. So where a section's arc passes the angle at which it
  takes one piece more, 95.6° for the first, the points that it is joined at
  jump, and the body with them
  (`work/lathe/a-lofted-arc-changes-its-parameter-where-it-is-written-in-one-more-piece.md`).
- The spacing `v` of three sections or more is still read off their control
  points, so a section written in more pieces moves the body between the
  sections (`work/lathe/a-lofts-spacing-reads-its-sections-control-points.md`).

### Where a loft's walls are cut

**A wall is cut where its surface is not smooth by construction**
(DESIGN `[topology.conventions]`, "A cut on a face"):

- **Around a section**, only where a section's own curve has a joint that
  is not smooth by its knots. An arc has none, however wide: it is written
  with one more degree in place of the joints between its rational pieces.
  So a lofted circle is as many walls as its author drew arcs. *Not yet*:
  a circle drawn as one arc is two walls, cut in the middle: two surfaces that
  are the two halves of the one, smooth across the cut. That is since no join
  reads a section that runs round a spline wall closed on itself
  (`work/lathe/a-join-does-not-read-a-spline-wall-that-closes-on-itself.md`).
  And three kinds of segment are still cut at every such joint
  (`skin::body_walls`), since as one wall they would lose a body that builds
  today. Each keeps the wall through its sections' *weighted* control points:
  - one whose wall is past the limit of degree, above;
  - one whose two sections touch at a point between an arc's pieces. One
    wall would pinch to a point inside its chart, and the match has no strut
    there to cut it at
    (`work/lathe/a-loft-whose-sections-touch-inside-an-arc-is-cut-at-its-writing.md`);
  - one of a loop to which some section gives one side and corners alone. The
    side is that section's whole turn, one closed edge between two struts.
- **Along the loft**, at each interior section when the v-degree is 1:
  one wall per segment per *slab*, the stretch between two sections. At
  a higher degree one smooth wall spans them all.

A strut or line rim is a side of both walls by construction, and is
stated as that shared row of both, so its certificate compares each wall
with the edge and reads the walls' contact along it. Where a wall
collapses beside it or its contact has no one class, for an arc rim, and
where a wall writes it in other knots than the edge's, or in weights a
rounding away, which the certificate can't compare, it is stated in one
wall and recorded with why (`Lofted::one_wall_junctions`). A copy that is
off the edge at the edge's own parameter refuses the loft. Slab walls that
happen to be coplanar stay apart, since no merge glues spline surfaces.

## The exact path sweep

`path_sweep` carries a profile rigidly along a planar chain of lines and
turns. A line leg is an extrude and a turn a partial revolve, a sharp
corner being a turn of radius zero. The body is one construction: a
start lamina per region, each slab's walls grown from the ring the last
one left, and an end cap per region. No joint face is made and nothing
is glued.

- **Walls collapse along the path as they do around the section.**
  Consecutive lines are one slab, and so are consecutive turns about one
  axis. A line segment that sweeps a plane on both sides of a joint is
  one face, never split.
- **Every other joint is G1**, and is stated as the row the two walls'
  charts share.

The steps, and what it refuses, are `src/path_sweep.rs`'s docs.

## A sweep along a path `[sweep.frame]`

**A sweep along a path is the solid that its section covers as it is
carried rigidly along the path without turning about it.** The kernel
builds that solid: exactly where it has the surface, and otherwise with
walls that are fits certified within ε of it, as a screw's are
(`[sweep.screw]`). So the path, the section and the frame it starts in
decide the body, and nothing else does. How many places a fit reads, and
its degree, are the kernel's to choose and no argument of a call.

**A surface fitted through copies of a section placed along a curve is a
loft.** It is written as one. It promises to pass through its sections,
and nothing about the curve between them.

Today the legs of a path are lines and arcs, and each wall is exact
(`path_sweep`). *Not yet*:

- a chain that leaves one plane
  (`work/lathe/a-path-sweep-refuses-a-chain-out-of-one-plane.md`);
- a leg that is a free curve
  (`work/lathe/a-sweep-along-a-free-curve-has-no-certified-wall.md`);
- a loft through placed sections is still offered as a sweep,
  `sweep_body`, which takes a number of stations
  (`work/lathe/a-fitted-sweep-strays-from-its-path-and-says-nothing.md`).

### The frame that is carried

**The author owns the first frame, and the kernel carries it by
one law, parallel transport**: the frame that turns about no tangent.
Frenet's frame is undefined on a straight run, and a fixed reference
direction would read the world's axes. What is said of stations below is
of a loft whose sections are placed along a curve (`sweep_places`).

- **What the law makes of a path is geometry, not a choice.** On a
  planar path the frame turns only about the plane's normal. On a helix
  of angle α the section rolls by `2π·sin α` a turn, like a rod bent
  without twist. A spring whose wire keeps a face to the axis is held to
  something other than its path: it is a screw (`[sweep.screw]`), and
  not this law.
- **The step is double reflection** (Wang, Jüttler, Zheng and Liu, ACM
  TOG 2008), fourth order in the step.
- **The roll is chosen at `f64`, and the frame is claimed at every
  lane.** The path is a constant of the model, so each station's roll
  depends on no variable and is a choice (DESIGN `[scalars]`). The carry
  runs once and hands each station a reference vector. Each lane then
  builds the frame from the path's tangent at its own scalar and that
  vector. So no claim rests on where the `f64` step landed. *Not yet:* a
  path held at a lane scalar, whose roll would depend on the variables
  (`work/onehome/a-path-held-at-a-lane-scalar-owes-a-roll-that-follows-it.md`).
- **The frame pivots about the path's start point**, so where the
  sketch's origin sits does not change the body.
- **A step refuses where it has no reflection**: two stations coincide
  (`PathStationsCoincide`), or the path leaves along the chord and comes
  back against it (`PathFoldsBack`). More stations cure a smooth fold,
  and only smoothing cures a hairpin corner. A planar U-turn is neither,
  and sweeps.
- **A section sits at its station's path parameter**, which on a
  rational path is not arc length. So how the curve is parameterised is
  part of what the loft goes through.

## The screw, and threads `[sweep.screw]`

The door is `screw_sweep`, and its steps, stances and refusals are
`src/screw.rs`'s docs. *Not yet*, each a unit of
`work/newverbs/a-thread-cannot-be-authored.md` or an issue beside it:

- cutting a screw's wall by anything but a plane square to its axis or a
  cylinder about it, so a hole with a chamfered or countersunk mouth cannot
  yet be threaded
  (`work/finethread/a-screw-wall-meets-a-cone-on-its-axis.md`);
- a bar exactly as wide as the thread's crest, its root or any other corner of
  its section, joined on its end or cut by its die
  (`work/newverbs/a-cylinder-as-wide-as-a-threads-crest-refuses.md`);
- a cylinder's cut of a thread too fine for the tolerance: at 1e-9 one of
  0.5 mm pitch on 14 mm, and at 1e-7 every ISO size
  (`work/finethread/a-thread-is-seldom-cut-at-a-loose-tolerance.md`), or of a flank
  within a hair of square to the cylinder, a round wire bored at its own middle
  among them (`work/finethread/a-rim-that-meets-a-cylinder-nearly-square-refuses.md`);
- a cut that takes a window out of a wall, as a groove in a twisted bar does
  (`work/finethread/a-cut-that-leaves-a-hole-in-a-wall-is-not-measured.md`);
- a cylinder within some micrometres of a corner of the section, or that
  grazes a round wire
  (`work/finethread/a-cylinder-that-grazes-a-section-is-undecided.md`);
- a cylinder's cut of a long thread in a time that does not grow with its turns
  (`work/finethread/a-long-threads-column-is-certified-chord-by-chord.md`), above
  all at a tight tolerance
  (`work/finethread/a-long-threads-chords-are-placed-among-its-rows-by-a-general-reader.md`);
- a profile of several regions
  (`work/newverbs/a-screw-sweep-builds-one-region-of-several.md`);
- a thread by its standard size
  (`work/newverbs/a-thread-is-written-by-its-standard-size.md`);
- a screw at a dual scalar
  (`work/finethread/a-screw-sweep-refuses-a-dual.md`);
- the self-crossing check reading the section, and with it the census of a
  thread of about ten turns or more, cut or not, which gives up
  (`work/newverbs/the-self-crossing-check-reads-a-screw-wall-turn-by-turn.md`);
- the census of a threaded part that a cut leaves in two pieces
  (`work/finethread/a-tapped-plate-cut-in-two-is-not-checked-whole.md`);
- two threads near enough for their boxes to overlap, in one cut
  (`work/finethread/two-threads-in-one-cut-refuse-each-other.md`);
- a flat face that stands clear of a thread but in a corner of its box
  (`work/finethread/a-face-beside-a-thread-refuses-by-the-threads-box.md`), or
  near the height where a cut took a wall's end off
  (`work/finethread/a-plane-where-a-cut-wall-used-to-end-refuses.md`);
- a split of a thread, which has a gate of its own
  (`work/finethread/a-split-reads-a-screws-wall-by-its-box.md`).

**A sweep carries a section by a motion, and the motion can be stated in
more than one form.** One form is a path. Another is a screw: an axis,
the climb for each turn (its sign is the hand), how far it goes (so many
turns, or so long along the axis), and how the section stands to the
axis. A form is kept as it was written. A constant turn about a straight
axis is written as a screw and never as a path with a roll, so there is
one way to say it. A path whose section rolls by a stated rule is a
further form, and until it exists a path sweep keeps `[sweep.frame]`'s
law.

**What is known of a screw is used, and not searched for.** Its wall
carries the motion and the curve that it moves, and is a fit certified
within ε of them, so it cannot stray from its helix and say nothing. Two
turns of it meet only if its section, read flat, meets itself. Its volume
follows from its section, and where it meets a plane, a cylinder or a
cone on its own axis is known in advance. What is proved of one turn is
proved of all.

**A thread is built as real geometry. Whether one can also be written
without its geometry is open**, because many threads in one part or one
assembly cost far more than plain cylinders do
(`work/newverbs/a-thread-may-be-written-without-its-geometry.md`). A wall
keeps what is known of its screw through every cut, and an operation that
drops it is a defect.

**A thread is a solid, and a part is threaded by subtracting it.** It is
placed as any body is, and its spin is part of the placement. A hole
takes away the thread itself, a tap; a shank takes away a die, the ring
outside the thread as far out as the thread's own major diameter, with a
margin that the thread's form sets. The call that threads a face writes
the tap or the die, its mates, and an assertion that the face suits the
thread.

**What was written is kept.** "M6" is a reference to a row of a table of
threads, so its pitch follows when it becomes M8. "M6 × 1" is a diameter
and a pitch. The clearance between two threads is a letter of the
standard or a written length.

## Blend vocabulary (BLEND-VOCAB-DESIGN V1–V4)

**The two blends differ only in their band.** They share the requests,
the predicates, the surgery and one error type, so what needs saying is
how a shared refusal names its verb.

- **V1 — The verb is attached once, at the door**: `BlendRefusal { verb,
  error }`. The recipe's `NodeErrorKind::Blend` is the same wrapper one
  layer up.
- **V2 — Everything inside is neutral.** `BlendError` and the shared
  recourses name no verb. A recourse is a claim about a second request,
  so a shared one must be true of both. An arm that only a ball reaches
  keeps ball language.
- **V3 — The machinery is `blend`-named and the doors are thin.** Three
  names stay `fillet` though both verbs use them: the `fillet3_*`
  predicates, since renaming would merge telemetry, and the persisted
  roles and `OpGroup::Fillet` in naming, where the minting node tells
  the verbs apart.
- **V4 — There is no second error enum.**

**The chamfer's arm table:**

| Support pair | Band | Trims |
|---|---|---|
| plane and plane | a plane strip | two lines |
| any two of plane (square to the axis), cylinder, cone, sphere and torus, about the axis of the circle they meet in | the cone through the two foot circles; a plane where the feet stand at one height, a cylinder where at one distance from the axis | two circles |

Both are closed forms of the chamfer's definition ("What a blend means").
*Not yet*: every other pair, which is judged by its growth ("What a blend
means") and refuses `ChamferArmUnsupported` where a band exists
(`work/canal/a-chamfer-along-two-crossing-cylinders-refuses.md`), and a
torus whose circle crosses the axis
(`work/canal/a-blend-against-a-spindle-sheet-refuses.md`). Everything
after the band is the fillet's own machinery.

## What a blend means

**A blend's result is a Boolean**: `S − R` under a convex band, which
removes material, and `S ∪ F` under a concave one, which adds it. `R` or
`F` is the region between the supports and the band. So a feature in or
across that region has the result set algebra gives it, whether or not
the surgery can build it, and **whatever the surgery cannot build
refuses, typed, before anything is changed**.

**A blend is defined by its edge, its two supports and one length**, and
by nothing about their kinds. The arms are the closed forms of the
definition.

- **A fillet's band** is what a ball of radius `r` sweeps while it rests
  on both supports, between the two curves along which it touches them.
- **A chamfer's band** is ruled. Each point of the edge has a foot on each
  support, at distance `d` from it in a straight line and in the plane
  square to the edge there. The band joins the two feet. So the setback is
  a distance in space, and no chart or path along a surface enters it.
- **The band is the one that the edge grows into.** As the length grows
  from nothing to the one asked for, the edge is carried to the ball's
  path, or to the pair of feet. Where that stops short of the length, as
  where the supports' offsets become tangent or the two feet meet, there is
  no blend of this edge, even if a ball of that size rests on both supports
  somewhere else, or a flat of that setback can be drawn between feet that
  have passed each other.

**A band with no closed form is fitted**, and is carved where its run
closes on itself. The run bears one face, whatever its walls' seams cut it
into, since a face is maximal and the band is smooth across them.

- **A wall's seam ends on the band's edge at an intersection**: the
  crossing of that edge with the half-plane of the seam, and never a
  sample. The band's own slit starts at one of these, where the ball's
  centre is solved in that half-plane and the fit starts from it. Each
  trim meets its own wall's seams in the order the edge does from there,
  each clear of the next by a length that an edge can have, so the start is
  a crossing for which that holds.
- **The other wall's edge runs through** there, with no vertex. So two
  walls' seams may stand in one order on the edge and in the other across
  the band.
- **It is carved after every band with a closed form**, and its reach is
  read on the body that they leave. So it meets them as faces.
- **It refuses where no fit lies within the tolerance** (`Unfitted`), and
  where the seams leave the slit nowhere to start (`UnbuiltRun`), which
  another drawing of the same solid mends.

The means are `blend/fitted.rs`, on the same moves as a rim's band
(`blend/cycle.rs`).

*Not yet*: a run that ends
(`work/canal/a-fillet-along-a-general-edge-that-ends-is-not-carved.md`),
seams that cross the band at two places or in another order at every start
(`work/canal/a-fitted-band-whose-seams-part-or-pass-refuses.md`), a wall
whose seam lies beside the edge and does not meet it
(`work/canal/a-seam-in-a-fitted-bands-strip-refuses.md`), a boolean or a
split that meets the band
(`work/canal/a-boolean-that-meets-a-fitted-band-refuses.md`), a
chamfer (`work/canal/a-chamfer-along-two-crossing-cylinders-refuses.md`),
and any scalar but `f64`
(`work/canal/a-fitted-band-is-derived-only-at-f64.md`).

**An edge that no arm covers is judged before it is fitted or refused**
(`blend/grown.rs`, on `geom_brep::growth`). Where no blend of the size
exists, it refuses `Ungrown`, which says what fails: the ball is caught
between the faces or fills a face's bend, a face reaches no farther than
the setback, the two contacts meet, or the band folds. Where one does
exist it is built, or refuses `SpineUnsupported` or
`ChamferArmUnsupported`.

- **Those two say something of the kernel and nothing of the part.** They
  are given, too, for an edge that is not judged: one with a support whose
  distance has no closed form, or whose two supports are not shown to cross
  along it.
- **A size is told as the one where the growth stops only where it is**
  (`UngrownWhy::Stops`, `first`). Otherwise the refusal says that no blend
  grows past it and that the growth may stop sooner, and names no place.
- **The supports are read whole, and not as far as the faces reach.** A
  blend that grows on them may still run off a face's edge, which the
  battery's own predicates read.

- **It is judged with the requested edges that it runs on into**, since the
  ball rolls on through their vertices. Two edges are one run where they
  lie on the same two stored surfaces, with the material on the same side
  of each and the same convexity, and no other edge of the pair meets them
  there. A rim that its walls' seams cut in three is judged as one closed
  path.
- **A request that stops short is told that first**: at a vertex where the
  edge runs on smoothly, the end rules are the ones that a chain with an
  arm has (`Seam`, `RunOut`), whatever the edge would grow into.
- **A limit of the reading is told as one** (`UngrownWhy::Undecided`), and
  never as a fact about the edge.

A **link** is one requested edge with its two supports, a **chain** is
links joined end to end, and a **foot** is where the edge of a band
meets another edge. From the ball that defines a fillet:

- **A smooth edge is left as it is**, under either verb. Where two faces
  meet smoothly, a ball resting on both touches them along the edge
  itself, so the blend is the edge. It leaves the request, which is
  otherwise unchanged.
- **A knife edge is filleted on the side its ball fits.** At a cusp or a
  slit the wedge says nothing, so the side comes from the relative
  curvature. The ball rests in the crescent, on the side both faces
  leave the edge by. A radius with no room refuses `KnifeEdge`.
- **A ball is decided to exist before any arm reads it.** Past some
  radius the supports' offsets do not cross, and that refuses
  `BallDoesNotFit`. So no arm takes the root of a negative number, and
  no later predicate reads one's poison.
- **A chamfer is decided to fit before its feet are read**, for the same
  reason. A foot on a circle in the section stands no further from the
  edge than the circle's diameter, and the band between the feet stays
  between the supports. Where either fails the growth has stopped, and
  it does not resume at a larger setback (`arms::setback_room` proves
  it): that refuses `SetbackDoesNotFit`.
- **A site is an edge, or a recorded line contact.** A contact has a
  crescent of void on each side, each blended as a slit's. What it does
  not yet take refuses `ContactUnbuilt` (`blend/contact.rs`).

## The band's reach (predicate 2)

Predicate 2 reads the region `R` or `F`, the band's **reach**, against
every face of its solid that is not a support of its chain, in any shell,
before any mutation.

| The face is | Then |
|---|---|
| clear of it | nothing |
| wholly inside it | the feature goes with the material, as inside a Boolean's tool. Its names resolve `Vanished` with the blend's verdict as the cause |
| crossing it | refuses: the surgery has no step that cuts the band against it |
| not certified as any of these, and no more work would certify it | refuses, saying that it is a bound and not a measurement (`bounded: true`) |
| not certified when the allowed work ran out, and nothing read showed that more would be in vain | refuses `ReachSpent`, which names the cap (`docs/DESIGN.md` `[failure]`). More work may still be in vain: a face shallow in the reach, or just touching it, can end here |

One verdict covers the whole request, whatever order it is read in: any
crossing refuses as a crossing, then any bound as a bound, and work that
ran out last. An in-band clearance refuses before that, at the face it is
read on.

**Another solid of the body refuses nothing** (`docs/DESIGN.md`
`[operations.operators]`). A blend acts on an assembly piece by piece. The
region `R` takes material off its own solid, so another solid changes
nothing about it, and none is read. The region `F` adds material, which can
reach another solid. The blend builds, and says what it reached
(`Blended::made`, the reading that every door makes of what it made):

| The other solid is | Then |
|---|---|
| clear of `F` | nothing |
| touching it and no more | nothing here: the touch is recorded, or said unread, with the other cells the blend made |
| certainly in it, crossing it or wholly inside either | an added overlap, naming the band's face and a face of that solid |
| neither certified | the pair is said undecided, naming both faces |

What the request's other bands take off the other solid is off it before it
is read. Along a crease of two planes, a flat face with straight edges is
read exactly (`blend/reach/beside.rs`), so such a pair is clear or an
overlap, but for a depth in the band.

**A touch that the body arrives with is read against what the blend cuts
off** (`blend/cut_parts.rs`): the strip of each support between its trimline and
the blended edge, and the piece of each side edge that goes with it. The
lineage names them removed, each in the body that the carve cut it in.
A band's own seam, or a junction's section, that takes the key of such a piece
is no piece of the edge: it lies on the band. The face that a band ends in is
named by which way its corner points there. Where the corner points out, the
band cuts a part of it off, or covers it, as a fill does to the wall or floor it
ends at, and that part is named with the strips. Where it points in, the band
gives the face more, as a fill does to the top it ends in. Such a face is named
as grown, whatever another band takes of it, and is read as made. What is named does not depend on
whether the body has a touch at all.

- *A touch wholly on them* goes, whether the band takes them off or covers
  them. One that lies partly on them keeps its record on what is left. What is
  left beside a round fill can go unread, and is said so.
- *A touch on a strip that `F` covers* is in the added material, so the two
  overlap there for certain, whatever the reading above says of the other
  solid's walls. It is one overlap with whatever that reading finds: two solids
  are said once, however many fills they meet in. A strip is covered where no
  band that takes material off meets its edge. At a corner where one does, it
  takes some of `F` too, so what lies on the strips there is read of the added
  material itself. The touch is read on what every band of the request leaves of the
  other solid, so one whose own band takes it off the strip is in no fill.
- *A touch at the trimline* is read there as any touch is, against what the
  band made. A solid that ends on it, from outside, touches it and shares no
  volume with `F`. One that leans from it into a chamfer's `F` overlaps it, and
  has no touch there. One that rests on the band's own face has that rest on
  record, which holds the trimline too.

*Not yet:*

- Over a curved support `F` is not certified to be all material, so there an
  overlap is certain only where a corner of the other solid, or the middle of
  an edge, lies in it, or where that solid holds the middle of `F`. A round
  face of the other solid that dips a little way into `F` can go uncertified
  over plane supports too. Both are said undecided, and never clear
  (`work/bypiece/a-fillet-round-a-curved-support-leaves-the-overlap-it-makes-undecided.md`).
- A band of the request that cuts the other solid, or that cuts the filled one
  at an end of the filled edge, is not read by which side of it `F` lies on. Nor
  is a band that fills an edge of the other solid. So a solid that is clear of
  `F` there, or flush with it, is said undecided too
  (`work/bypiece/a-fill-flush-with-the-cut-of-another-piece-is-said-undecided.md`).

**What is taken today** is a feature inside one straight band: a
through-feature between its two caps, at either band, and on the
plane–plane band a cup on one end face, or on one support's strip where
the band is one link cut off at both ends. The rest that lies inside
refuses `WhollyInside`, or as a bound where nothing can certify it. A
support's own holes and notches are read first, by the clearance screen
and the ring meters, and refuse there (`blend/consume.rs`,
`blend/reach.rs`).

**The recourse names the reorder**, beside a smaller blend and moving
the feature. `fillet(subtract(body, hole))` becomes
`subtract(fillet(body), hole)`, with the edges picked again on the
earlier body. That gives the same body where the feature has the band's
own sign and did not split the edge, since difference commutes with
difference and union with union. Otherwise it is another request. Either
way the Boolean has to serve that band against that feature, and may
refuse. A feature born with the edge has no reorder, and the sentence
says so.

**At a corner each band's own reach ends square to its edge, at the edge's
end**, and, where two straight bands mitre at a corner that points out, in
the mitre's plane too, so between two mitres the bands across a short side
meet only where the face closes. *Not yet* at an overrun, where the walls
lean unequally: a band's window runs on there past the corner, and a drafted
plate with a clipped corner refuses far under that size
(`work/band/a-drafted-plate-with-a-clipped-corner-refuses-at-a-third-of-the-size-that-fits.md`).
At a corner that points in, solid stands past both ends. What
the two bands take there is one region: past both ends, under the shared
face, short of both trims, outside both bands, and no farther from the
vertex than their seam goes (`reach::turn_reach`, which says why nothing
else goes). Beside a round rim the other wall bounds a band only near the
vertex of a corner that points out (`reach::walls_near`), since its carrier
runs on past the wall, with material on either side.

*Not yet:* a mixed corner's reach holds some air that its patch leaves,
so a feature there refuses as a bound
(`work/band/a-mixed-corners-reach-holds-the-air-its-patch-leaves.md`).

**A band with no axis is read from its growth.** Where the ball's centre
runs along no line or circle, there is no radius or height to read `R` or
`F` in. The growth proved a ball at each station and at each radius from
nothing up to the final one, and the region is the union of the short arcs
between their two contacts. So it is held in boxes, each about a range of
stations, of radii and of places along the arc, and a box is cut until a
bound of its distance clears the face. What is not shown clear refuses as a
bound, never as a crossing. The supports are the one thing that the region
touches, in the strip its contacts sweep, so what is read there is whether
the strip stays on them. **A band is of the edges its growth went over**, and
one put together from any others is refused. Another solid refuses nothing here
either, as beside any band: it is read where the band adds material, and what is
not shown clear is said, as an overlap where a corner of it or the middle of an
edge lies in the fill, or it holds the run's first vertex, and else undecided.
Today's means is `grown_neighbours`, and the head of `blend/reach/grown.rs`
lists what it reads and what it leaves out.

*Not yet:* a chamfer's region is not kept
(`work/canal/a-grown-chamfers-region-is-not-kept.md`). Nor is a band read
against a far part of itself
(`work/canal/a-grown-bands-far-parts-are-not-read-against-each-other.md`).
Another solid that only touches a grown fill is not shown clear, so it is said
undecided, where the table above says nothing.

## Fillet arms and the seam vertex (ARMS3-DESIGN A3-1…A3-3)

**Two coaxial supports are one row.** In the half-plane through the edge
each support is a line (a plane, a cylinder, a cone) or a circle (a
sphere, a torus). The ball's centre is where the two, each moved off by
the radius, cross, and the band is the torus that crossing sweeps. Two
such curves cross twice. The edge's own crossing is the one the arm
takes, and it stays on its side of the pair until the two crossings
meet, which is where `BallDoesNotFit` refuses. The row is chosen by the
axis the supports share, not by the edge: a torus and a plane through
its axis meet in a circle too, and refuse.

**A3-1 — Two spheres are a row of the coaxial family.** They meet in a
circle about the line through their centres, so the pair is coaxial by
construction and nothing measures it. The ball rests on the material
side on a convex chain and in the void on a concave one, the one fold
every arm spells.

**A3-2 — A valence-4 seam vertex is not a corner.** Where a chart seam
crosses a smooth rim, the surface is smooth through the vertex and no
ball rests there. So no end rule applies, and a chain that stops there
refuses `UnbuiltEnd::Seam`, whose recourse is to request the whole rim.
The surgery carves that rim whole, as one band, on either material side.
The rule this fixes is that **a recourse must be true at every site its
tag can fire**.

**A3-3 — A run-out in the middle of an edge is not implemented.** A band
that stops at a station with no vertex could end in a ball's cap or
taper to nothing. The ball cap is the presumptive first when a consumer
comes. How each end is chosen, and any setback, are left for that
design.

## Where a band ends, and where it turns

**A band ends where it meets the face it runs into**, and the request
decides which face that is. At a vertex of three edges between planes:

| Edges requested | The end | What it is |
|---|---|---|
| one | the **cut-off** | the end face's section of the band: a chord for a chamfer; for a fillet a circle where the face is square to the edge and an ellipse otherwise |
| two | the **mitre** | the two bands meet along their intersection. Where one band's foot on the third edge is further, that band is cut off past the mitre by the other band's face of that edge, the **overrun** |
| all three, rounding one way | the **patch** | the ball at rest, a triangle of a sphere, or the chamfer's plane through the three feet |

- **Mitre or overrun** is decided on two readings, the gap between the
  feet and the overrun's chord, because a small gap can carry a definite
  chord. Both zero builds the mitre, both definite the overrun, and
  anything else escalates. Feet that coincide are a coincidence decided
  from values, and are recorded as one, as the battery's other zero
  verdicts are.
- **A corner that mixes convexities** has an *odd* edge, the one that
  rounds unlike the other two, and `E`, the face it does not lie in. The
  odd edge alone, or the other two alone, ends as in the table. With all
  three requested, the odd band is cut off in `E`, and the pair runs on
  through a link that rests on `E` and on the odd band: a fillet's
  torus, a chamfer's mitred strip. It needs `E` square to the odd edge,
  and refuses `ObliqueMixedCorner` otherwise. The odd edge with one of
  the pair is a chamfer's overrun, and for a fillet refuses for good:
  the other band would stop where its edge runs smoothly into the odd
  band.
- **A ruled band**, about a straight spine between curved supports, is
  cut off the same way by the one plane face at its end.
- **A band about a circular rim**, a torus or a frustum, is cut off
  where the end face holds the rim's axis, as a revolve's cut face does:
  the section there is the ball's circle, or the frustum's generator.
  A face that misses the axis by a hair holds it where the section
  stands within the tolerance of the face, however far off the axis is.
  Any other plane cuts it in a curve with no stored carrier, and refuses
  `ObliqueEndFace`
  (`work/band/a-round-rim-ends-at-no-oblique-or-curved-face.md`).

**Two bands meet where their trims' offsets agree, whatever the two rims
are.** Each band leaves the face the two edges share at its trim, and at
one depth below it both have moved back out by one offset. So, seen square
to that face, the seam is the curve equally far from the two rims: the
mitre plane's trace between two lines, a parabola between a line and an
arc, and between two arcs an ellipse or a hyperbola, or a line where they
have one radius and curve the same way. It runs from the trims'
crossing to where the bands end, which is one point of the third edge
where the two walls lean alike off the shared face.

- Between two chamfers the seam is a conic, held exactly. Between two
  fillets with an arc among them it has a closed form and no curve kind of
  its own, so it is fitted through its own points and certified against
  both bands, up to the point on the shared face where the two bands touch.
- **The seam is the one that the corner grows into.** As the size grows the
  trims' crossing leaves the vertex, and where the two trims come apart
  there is no corner of that size. The size at which they do is known, and
  the refusal, `BandsApart`, names it. For the segment of a disc it is half
  the segment's height.
- **The trims of the whole request have to go round what is left of a
  face.** Past the size at which the face between the bands closes, each
  corner and each band can still be read: a triangle's three bands meet in
  pairs at any size. So on each flat face where two requested edges meet at
  a corner the trims are read together, straight and round: each has to run
  the way that its edge does, and no two may cross but at the corner they
  share. The refusal, `FaceCloses`, names the size at which they stop doing
  so, which for a triangle is its incircle's radius, and the least where
  more faces than one close. `BandsApart` names it too where it is the less.
  Left out are a face whose requested edges are all tangent to one another
  or a whole circle, a side that is cut off at an end face or ends at a
  corner of mixed convexity, and a band that has gone right over a hole,
  whose trims cross nothing: other checks read those.
- **All three edges beside a round rim** take the fillet's patch, as
  between planes: the ball at rest stands one radius below the trims'
  crossing, touches the shared face there and both walls, and all three
  bands end on great circles of it. So no seam is read, and a corner nearly
  tangent builds as far as its upright edge does alone.
- *Not yet*, beside a round rim: a fillet whose two bands cross at too
  small an angle for the certificate. It refuses at every size tried within
  a degree of tangent and close under the largest size, and at scattered
  sizes at wider angles, the more of them the coarser the tolerance
  (`work/band/a-round-corners-fillet-refuses-where-its-bands-cross-at-a-small-angle.md`);
  walls that lean off the shared face, alike
  or not (`work/band/a-round-corner-over-walls-that-lean-refuses.md`); a
  chamfer of all three edges, whose upright has no strip
  (`work/band/chamfer-over-an-upright-edge-of-a-round-wall-has-no-strip.md`)
  and whose patch waits on it
  (`work/band/the-chamfers-corner-patch-over-a-round-wall-is-not-built.md`);
  all three where the upright rounds unlike the rims, which refuses
  `RoundMixedCorner`
  (`work/band/a-mixed-corner-with-a-round-rim-builds-no-link.md`);
  and a turn on a curved shared face
  (`work/band/a-round-rim-and-the-upright-edge-at-its-end-meet-in-no-mitre.md`).

**A chain runs on where its links are tangent** (predicate 4), and at a
definite turn it is two chain ends. Tangency is what lets one band run
through, and is no condition on the request. *Not yet*: a definite turn at
a round link builds only where the two edges round alike and share a flat
face, and at a ruled link not at all. Each refuses `ChainNotG1`, but a
chamfer's ruled link, which has no strip and refuses
`ChamferArmUnsupported`, or what its growth tells, first.

- **A junction of links on different supports**, a line into an arc, is
  one more station: each link keeps its own band face, and the two share
  a section, the ball's circle or the chamfer's generator. The bands
  must share it, or it refuses `UnsupportedChain`.
- **Links on one support pair, across a cut** between two faces of one
  surface, are one band face.
- **Every strip is metered within its own link's window**, so an edge
  that only passes the window does not refuse.
- **Closed rims of one request share faces freely**, whatever their
  shapes and in whatever order they are asked for. Two whose bands meet,
  or have passed one another, on a shared face refuse before anything is
  carved.

**A band end that is not built refuses as one type**,
`BlendError::UnbuiltEnd`, whose tag is the reason and carries only its
site:

| Tag | Site |
|---|---|
| `RunOut` | the edge runs on smoothly into one that was not requested, which it names |
| `CurvedEndFace` | the end face is not a plane. A fillet's section there has in general no stored carrier |
| `ObliqueEndFace` | the end face of a band about a circular rim does not hold the rim's axis |
| `BandsApart` | at a corner with a round rim, the two bands' trims no longer cross on the face they share |
| `FaceCloses` | the trims on a face no longer go round what is left of it: an edge's runs backwards, or crosses another's |
| `NearlyTangent` | at a corner with a round rim, the two edges cross by no more than the tolerance, so they are as good as tangent, at any size |
| `SeamUnread` | at a corner with a round rim, two fillets cross too close to tangent for the seam to be certified at this tolerance: the edges are nearly tangent there, or the bands are about to come apart, or the tolerance is coarse |
| `WallsLeanApart` | at a corner with a round rim, the two walls lean differently off that face |
| `RoundMixedCorner` | all three edges of a corner with a round rim are requested, and the one between the two walls, which it names, rounds unlike the rims |
| `FootInsideAFace` | a foot lands inside a support and not on its rim |
| `FeetCross` | two ends' feet cross along one edge |
| `Valence`, `DependentNormals`, `Seam`, `Indeterminate` | the vertex is not a trihedron that can be read |

*Not yet:*

- a chamfered rounded outline refuses at `Interval` at ε = 1e-12
  (`work/band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12.md`),
  and a section beside its frustum's apex at 1e-9
  (`work/band/a-chamfer-section-beside-its-frustums-apex-does-not-admit-at-interval.md`);
- an oblique mixed corner
  (`work/band/an-all-three-mixed-corner-chamfer-at-an-oblique-shared-face-refuses.md`).

**Names.** An end's curve is `EndArc { vertex, edge }` and its feet
`FootVertex { vertex, support }`; a patch is `CornerFace { vertex }`; a
junction's section `BandSection { vertex }`. A turn adds `Mitre { vertex
}` and `TurnFoot { vertex }`, the second one name whether the feet
coincide or not. An edit that carries a corner across that coincidence
moves the overrun's names to the other band.
