# `sweep` — solids from profiles, and the edge blends

`sweep` turns a `profile::ValidatedProfile` into a closed B-rep solid
(faces on stored surfaces, edges on stored curves, glued by half-edges)
and blends the edges of one. The sweep verbs are extrude, revolve, loft,
station sweep and path sweep, all driving `topo`'s certified Euler
operators over one shared lowering. The blend family is the constant-radius rolling-ball
fillet and the equal-setback chamfer: one validity battery run over the
inputs before any surface is minted, one table of analytic arms, one
in-place composition surgery that splits the supports along stored
trimlines and grafts the band in, one birth record per minted entity,
one verb-neutral refusal vocabulary. Nothing is sampled or approximated.

The fillet design proper (the battery's six predicates in binding
order, the arm table, the corner-configuration scope) is in
`crates/geom-brep/README.md` under CURVED-DESIGN C8. What is not yet
built (mid-curve run-outs, the canal-surface blend, chamfers over
other curved supports) is registered in `docs/KERNEL-VERBS.md`; the canal blend is
`docs/DESIGN.md` frontier (f).

## Where in the code

| Concern | Module |
|---|---|
| Extrude: translational sweep along the sketch normal; caps, walls, hole rings, rim upgrades | `crates/sweep/src/extrude.rs` |
| Revolve: axis and angle conventions, partial wedge and full ring, seam meridians, the `tube_along_arc` torus door, a path sweep's turn leg | `crates/sweep/src/revolve/` (`mod.rs`, `axis.rs`, `partial.rs`, `full.rs`, `leg.rs`, `surfaces.rs`, `upgrade.rs`, `tube.rs`) |
| The exact path sweep: a profile carried along a planar chain of line and turn legs, one body of extrude and revolve walls | `crates/sweep/src/path_sweep.rs` |
| Loft and station sweep bodies (`sweep_body`): extrude's topology over NURBS walls, slab by slab at v-degree 1 | `crates/sweep/src/loft.rs` (`loft_body`, `loft_profiles`, `sweep_body`), `crates/sweep/src/skin.rs` (`body_walls`) |
| Skinned and swept NURBS surfaces (the definitional geometry, not an approximation) | `crates/sweep/src/skin.rs` |
| The lowering every profile sweep shares: traversal order, carriers, cosurface decisions, the start lamina, the wall builder, the strut, joint and cap-rim descriptions | `crates/sweep/src/swept.rs` |
| The two blend doors, one per verb; each attaches its `BlendKind` once | `crates/sweep/src/fillet.rs`, `crates/sweep/src/chamfer.rs` |
| Shared blend vocabulary: `BlendKind`, `BlendRefusal`, `BlendError`, `UnbuiltEnd`, `OddEdge`, recourse sentences | `crates/sweep/src/blend/mod.rs` |
| Validity battery, per-verb predicate gating, arm dispatch (`coaxial_arm`), `is_seam_vertex`, the verdict (`BatteryVerdict`) | `crates/sweep/src/blend/battery.rs` |
| The chain model: `Link`, `Chain`, `Junction`, `ChainClosure`; the walk into chains (`walk_chains`) and the break at turns | `crates/sweep/src/blend/chain.rs` |
| The trihedron two edges make at a vertex (`Trihedron`), read seeded by two links or about its third edge, and why a reading fails (`Misread`) | `crates/sweep/src/blend/trihedron.rs` |
| The band-end model predicate 6 hands the plans: the per-end verdict (`BandEnd`), `EndSection`, `Turn`, `TurnMeet`, `TurnRunOut`, `Overrun`, the mixed corner (`MixedVertex`) | `crates/sweep/src/blend/band_end.rs` |
| Analytic arms: sheet derivation, `BlendArm`, chamfer strip and frustum, corner ball | `crates/sweep/src/blend/arms.rs` |
| Admission tokens (holding the value is the fact) | `crates/sweep/src/blend/admit.rs` |
| Assembly front doors, `Blended` result type, octant charts | `crates/sweep/src/blend/build.rs` |
| In-place composition surgery: the door, the plans, the ring check, the description pass, the one `kef` door; the closed-rim walks (ladder rims, annulus rims across seams, mixed rims) | `crates/sweep/src/blend/surgery.rs` |
| Predicate 2's reach: every band against every face of the body that is not a support of its chain, in any shell, before any mutation | `crates/sweep/src/blend/reach.rs` |
| The carve that takes a feature wholly inside a straight band's material, removed or filled: the grouping into features, and the walk that removes one | `crates/sweep/src/blend/consume.rs` |
| The open bands: the plane–plane band with its trihedral corners, the ruled band with its transverse cut-off | `crates/sweep/src/blend/open/planar.rs`, `crates/sweep/src/blend/open/ruled.rs` |
| A junction between links on different supports: its feet and section, or its crossing of a cut (`carry_through`, the annulus's crossing too), the mate split, the retiring `kev` and its records, for the closed mixed rim and the open band alike | `crates/sweep/src/blend/junction.rs` |
| Birth records (`BlendNaming`) the document layer turns into names | `crates/sweep/src/blend/naming.rs` |

## The band's reach (predicate 2)

A band changes the material between its supports and its blend surface:
a convex band removes it, a concave one adds it. The blend's result is
that change as a Boolean (C8): `S − R` under a convex band and `S ∪ F`
under a concave one, the region read from the supports' carriers and
the band's ends, so a feature in or across the region has the result
set algebra gives it whether or not the surgery builds it. Predicate 2
meters that region — the band's REACH — against every face of the body that is not
a support of the chain, in any shell, and reads each face as clear of
it, wholly inside it, or crossing it. A feature wholly inside the reach
goes with that material, as a feature wholly inside a Boolean's tool goes
with the tool: the carve that consumes it takes its faces, edges and
rings, and the verdict is logged in the blend node's verdict log (under
`BlendDecision::FaceClearance` and `BlendDecision::RingClearance`), so that a later
reader of one of its names resolves `Vanished` with the blend's verdict
as the cause (`PredicateFlip`). The carve is built at a straight
band's cut-off: the ruled fillet's, and the plane–plane fillet's and
chamfer's (below), a through-bore under a convex band and a bar
between the end walls under a concave one; and on the plane–plane band
a cup on one end face, a blind bore under a convex band and a pin under
a concave one
(`band_one_cycle_members::a_blind_bore_and_a_pin_go_with_the_band_at_every_scale`),
and, where the band is a whole chain of one link cut off at both ends,
a cup on one support's strip, a dimple under a convex band and a boss
under a concave one
(`band_strip_mouth_cups::a_dimple_and_a_boss_go_with_the_band_on_either_support_at_every_scale`).
The strip's cup is read in three steps. The ring carry-through pass
reads its mouth against the strip itself, across the edge, as a cap's
cycle is read against its sliver: wholly inside it, the ring joins the
request's verdict as a cycle the band may take; any other ring is
metered against the trimline as before, so one crossing it refuses
`RingClearance`. The clearance screen stands down on a ring that
reading reads inside or crossing, and only on its pairs with the edge
whose strip holds it, so the verdict decides it. The reach reads the
cup's faces in the band's exact core less that support's side, their
other edges in the whole core, so the cup lies on the material's side
of the support, as its mouth does. A wall ruled along the support's
normal pays nothing for its run along it where that section is convex
(the chamfer's) or the face lies on the support's side of the fillet
ball's centre, within which each line along the normal meets each of
the section's deeper sets in one segment; elsewhere it pays its run
across the spine, so a cup reaching past the ball's centre at an acute
dihedral refuses as a bound
(`band_dihedral_cups::an_acute_strip_cup_whose_wall_crosses_the_kept_disk_refuses_as_a_bound`).
Every other inside case refuses as one the rule defines and the surgery
does not build, at the meter that reads it: a void or an island with
no cap cycle `BlendError::WhollyInside`; a cup on the ruled band, whose
far faces have no exact core to be read in
(`band_one_cycle_members::a_pin_inside_a_concave_ruled_creases_fill_refuses_as_a_bound`),
or a hole whose mouth a concave fill covers, a bound where its wall
meets the end face's plane, as is a cup on a strip of the band's
opposite sign (a boss under a convex band, a dimple under a fill:
`band_strip_mouth_cups::a_cup_of_the_bands_opposite_sign_on_its_strip_refuses_as_a_bound`);
and a ring on a support that the strip meter reads neither inside nor
crossing (one touching the trimline), one beside a band ending at a
mitre, a turn or a corner, or a notch across an end wall, a boundary
feature of the support, at the clearance screen
(`FaceClearanceUncertified`), nearer the edge than the band sets back.

A face crossing the reach refuses as an unbuilt case too: building it
needs the band face cut against the faces that cross it, which the
surgery has no step for, and most of those surface pairs are outside
the Boolean's intersection table. Such a feature meets the clearance
screen (`FaceClearanceUncertified`), the reach (`FaceClearance`) or a
ring meter (`RingClearance`), and those recourses
(`FILLET3_CLEARANCE_RECOURSE`, `FILLET3_RING_RECOURSE`) name the
reorder beside a smaller blend and moving the feature clear: a feature
that came after the edge is applied after the blend instead, so
`fillet(subtract(body, hole))` becomes `subtract(fillet(body), hole)`.
The blend's edges are then re-picked on the earlier body, since a
selection written on the feature's output names the feature's node
(`From { read, of }`, N1 in `crates/editor-core/src/names/README.md`)
and does not resolve upstream. Where the feature did not split the
edge, the reorder gives the same body for a feature of the band's own
sign (a hole under a convex band, a protrusion under a fill), set
difference and union each commuting with themselves, and the other
body for the opposite sign. An edge the feature split re-picks as its
whole parent edge, so the band runs the whole edge rather than the
piece picked, and the reorder is a different request. A feature born
with the edge (a hole in an extruded profile) has no reorder, and the
sentence's condition says so. The reordered request builds where the
Boolean serves the band against the feature, a chamfer's plane strip
against a bore and either band against a bore parallel to its edge
(`blend_recourse_followability::the_ring_recourses_reorder_leg_builds_on_a_parallel_bore`),
and refuses at the Boolean where it does not yet, a fillet's cylinder
against a skew bore
(`blend_recourse_followability::the_reorder_leg_builds_where_the_boolean_serves_the_band`).

The supports' own
boundary features are judged first, by the battery's screen and the
surgery's exact ring and boundary meters; the reach runs after them,
before any mutation. A face not certified clear is read against each
region that is a band's material exactly (plane supports, or a whole
rim over a plane and a cylinder). It crosses the region when one point
of its own boundary lies inside and another outside, and refuses
`BlendError::FaceClearance` as a measurement (`bounded: false`). It is
wholly inside when every cell of its box that may hold a point of its
surface lies inside. Anything else is a bound. The readings, with the
cut-off end-face meter's below, make one verdict for the request, in
whatever order they are read: a crossing anywhere refuses as a crossing,
then a bound refuses `BlendError::FaceClearance` (or the end-face
meter's `RingClearance`) with `bounded: true`, and only a request whose
every face and end-face cycle not clear is read wholly inside refuses
`WhollyInside` (a tie on the margin names the least entity, so the
refusal is the same in every read order). The cell walk never reads
inside a face that touches the region's boundary, so on an exact core a
through-feature's wall, which meets the window's end plane, reads as a
bound whatever its rings read at the cap. A straight band's
reach reads such a wall through its boundary instead: the ruled band's
always, and the plane–plane band's for a wall its exact core read as a
bound (that boundary reading runs first, so a wall with a point in
kept material still refuses as a crossing). Each edge of the face is
certified inside the prism the band removes or fills one of three
ways: an edge of a cap cycle read inside the sliver, its depth
projected along the spine; an edge read inside the band's exact core
piece by piece, each piece of a line, circle or ellipse inside the box
its carrier's speed bounds it to (a plane–plane band's only, the ruled
band's bounds enclosing its material rather than being it); or a line
between two vertices so certified, which strays from the spine by its
run times its tilt. A face on a plane not parallel to the spine
projects one-to-one onto the section's plane, onto the region its
boundary encloses there, and the section is simply connected, so the
face lies inside at its boundary's least depth less the lines' stray;
a face on any other surface ruled near the spine (a cylinder's axis, a
plane's direction nearest it) lies inside when that depth also exceeds
how far its rulings stray over its extent (`reach::prism_inside`).
Where the caps' slivers are read as a chord end's exact triangle (the
chamfer's) the section is convex and the reading owes no slack: every
point of such a face is a convex combination of points at least the
least depth inside, and the distance from a convex region's boundary
is concave inside it, so the least depth is the reading. The prism's
slice in a cap's plane is the sliver the cap meter reads, so the two
readings agree on what dies by construction. A face the cell walk
reads inside a straight band's exact core lies in its prism too. A
request whose verdict is then inside groups the faces read inside into
features, joined by the edges they share, and the carve takes each
whole or refuses `WhollyInside` (`blend/consume.rs`). What it takes is
a through-feature between one band's two caps, an annulus of faces
(`V − E + F − R = 0`, `R` their rings), or a cup on one cap, a disk
(`V − E + F − R = 1`), each face read inside that band's material and
joined only to the others or to the cycles read inside on the caps; a
face's rings are bridged to its outer cycle first. The faces, edges
and vertices it takes are recorded as retired (`BlendNaming::dead`).

Each reach is an intersection of 1-Lipschitz bounds: per link, the
cross-section between the supports, the sector the ball's arc subtends
and the ball (the chamfer's triangle), run along a straight spine over
the edge's window and closed by the plane of the face each end runs
into (at a mitre the other band's support, which the band's section
passes no later than the mitre's plane of symmetry; at a mixed turn,
the odd edge with one pair edge, the pair band's in the odd strip's
plane), or revolved over the whole turn of a circular one; per uniform
corner patch, the three supports, the three band-end planes and the
ball. A mixed corner's patch changes material on both sides of its
reflex dihedral, so no support but `E` bounds it: the fillet's reach
is the section the torus leaves between `E` and the odd band's
cylinder, revolved over the wedge between the pair's two rests (on the
torus centre's side of `E` and `E`'s side of the plane through the
centre, between the odd band's radius and twice it about its axis,
outside the torus's tube); the chamfer's is the mitred strip's prism,
the convex hull of its two mitres' section triangles. Each holds the
material the patch changes, and with it some the result leaves as it
was, where the odd band's fill and the patch cancel: the air below the
torus or the strip at a flush corner, the boss's own material at an
inset one. A feature standing there refuses as a bound
(`work/band/a-mixed-corners-reach-holds-the-air-its-patch-leaves.md`).
Where the region's boundary is the material's own, on the reflex side
and beside the pair's strips, a feature that enters it by `100ε`
refuses and one `100ε` clear builds. Each link at a corner
runs its window to where its band meets the patch (at a mixed corner,
a pair band's rest or mitre and the odd band's `E`) and is its band's
own material past the patch: from the vertex at a uniform corner, and
at a mixed corner past the rest, the mitre's far end, or the torus
centre's or the crossings' station along the odd edge. A patch's
support is replaced where it lies in the patch's region, its own side
read out. The faces are pruned
by their certified boxes (`topo::FaceBoxes`); a face on a surface of
revolution about a circular band's axis is metered in the band's
meridian sheet over its own extent along its trace (read off its
boundary: the azimuth it winds, and on a sphere the sign of
`∮ (z − z_c) dθ`, say which singular points it covers), every other face
on cells of its box in space, and a face's margin is the least lower
bound over its cells. A link's reach skips its chain's supports, the
faces at its own two vertices that its window ends in (the faces the
band runs into, which predicate 6 and the surgery judge: a plane the
window is capped by, or a corner patch's support; a face at another
link's end is metered like any other), and any face on a support's own
stored surface (which can touch the reach only on its boundary). Two bands of one request are read together: a support of
the other chain is metered by what survives that chain's band, the other
band's new surface is metered as a face (but a concave band's surface
against a convex band's reach, whose removed material the concave region
overlapped), and two chains that meet at a vertex are left to the corner
predicate, or at a turn to the turn's verdict and the mitre, where the
bands meet by construction.

Consumers: an island standing in a filleted cavity, on one shell and as
a second solid, and a thin revolved wall whose convex inner fillet
leaves through the far wall, all refused; the teapot lid's dome, a
sphere zone beside the flange's band, clear
(`crates/sweep/tests/blend_band_reach.rs`); an island filleted in the
same request as its cavity, its convex round receding from the void's
concave one, clear (`blend_per_shell_carry`); a void under a box's
convex mitre and an island beside a cavity floor's concave ones,
refused inside the bands and built clear of them
(`band_planar_mitre`).

## Walls: one per run

A *run* is a maximal chain of adjacent profile pieces that profile
validation's joint verdict puts on one carrier (decided once per joint,
by a margin that reads both legs, so neither traversal direction reads
it differently; the sweep and the names read that record, and the edit
door instead compares the partition the program's structure draws at
generic values, read off its shape, `crates/editor-core/REFERENCES.md`
DM7) — collinear lines, cocircular
same-turn arcs — however the author wrote them (a declared straight
continuation, a station kept on a side, a raw collinear polygon). Extrude
and revolve build ONE wall per run on every carrier kind, so no sweep mints
a same-key adjacency for a merge to undo. The one exception is a run that
is the whole closed loop of k ≥ 2 pieces (a circle split at authored
stations): it keeps its authored cuts (C12.5). A one-piece closed loop is
one wall whose strut is its wrap edge (D1) in extrude and revolve:
extrude's cylinder wraps `u` across it, a partial revolve's torus wraps
`v`, and a full revolve's torus is one face closed both ways, its
meridian and its latitude circle each a wrap edge. A loft cuts it at its
sub-arc joints, below.
A station inside a run has no entity in the body: a cap carries the run as
one rim edge, as the wall is one face (`docs/DESIGN.md`, maximal edges),
and a partial revolve's run of on-axis segments is one axis edge. It
stays in the profile, where `ProfileVertexRef` names it. A half turn's
caps are one plane facing one way across each axis edge, so the revolve
ends with the merge that makes them one cap (`docs/DESIGN.md`, maximal
faces), reported on its key bundle: the axis edges lie inside that cap,
and a meridian that meets its twin at a pole is joined to it.
**A loft's correspondence is written on the loft.** Which point of one
section joins which point of the next is information the sections do
not hold, so the loft states it, as its **match**, and the kernel never
supplies one. A match is stored as the rule, so it follows an edit to a
profile. It yields the loft's **struts**: a strut is one seam, through
one point of each section, and one wall runs between consecutive
struts, loop by loop. Every vertex of every section, a joint between
two runs whether or not the outline turns there, lies on a strut.
Across sections nothing declares two walls one surface, and the station
pins the ruling. A match that does not decide the walls refuses, naming
the sections as the author sees them and a match that would build.
Loops pair outer to outer and holes in written order (Ev, PR 3102), and
different hole counts refuse.

Today's means are three matches.
- `in_order`: strut k passes through vertex k of every loop, counted
  from each loop's written start (Ev, PR 3102), so a written start
  carries a twist. It needs the same number of vertices on every
  section, and at least one.
- `wrap`: two points correspond where one plane touches both sections
  with both on one side of it. For sections in parallel planes these
  are the points where the two outlines face the same way. So a
  straight side meets a point or a parallel side, and a corner fans
  over the stretch of the other outline that faces its range of
  directions. Between two sections the body is their convex hull, and
  every wall is developable. It reads no written start and no centre.
  It needs convex outlines, it refuses where the band does not decide
  whether two sides are parallel, and today it refuses sections in
  planes that are not parallel.
- `struts`: the author's own list. Each end is a vertex, a station, or
  a side and a fraction along it by arc length.

What is not built: a loft holds no match yet. It pairs the sections'
pieces in written order and refuses unequal counts
(`work/loftmatch/plan.md`).

The skin writes an arc wider than the sub-arc ceiling (about 95.6°) as
rational-quadratic sub-arcs joined at a double knot, and the compatible
net carries every section's joints in every row, so a segment's skinned
surface is C⁰ in `u` at the union of its sections' joints. The loft cuts
the wall at each, one wall per sub-arc, with a seam at each joint
(DESIGN [topology], quoted below). The seam's wedge is whatever the
walls make there, read by `topo::edge_wedge` like any edge's, not
assumed. It is 180° where every section's joint there is a joint of
arcs of one sweep, so of one weight (as a sweep's rigidly moved section
is), or at v-degree 1, and not in general: where the sections' arcs
differ, a joint each holds at the same `u` still parts the two walls'
normals at v-degree 2 or more. A lofted circle
is four walls, and a one-segment loop's full turn is four walls with no
wrap edge. Each section's segment is cut where its own curve reaches
the joint, so a section whose arc has fewer sub-arcs, or a line, is cut
there too, and its rim pieces lie on its own carrier. The cut follows
the sub-arc ceiling: the face count of a lofted arc wall moves with it.
At v-degree 1 through three sections or more it builds one wall per
segment per slab (the stretch between two consecutive sections): the
skinned net's control rows are its sections, so slab `s`'s wall is rows
`s` and `s + 1`, a single ruled span in `v`, and the loft is `k − 1`
two-section lofts glued at the shared sections. A degree-1 wall through
three sections or more is not C¹ at its interior sections by its knot
structure, so the loft cuts there (DESIGN [topology]: "a wall keeps the
cuts its author wrote: the kernel adds none, except where a face or edge
carrier is not C¹ by its knot structure").
Each interior section is a ring of edges on the placed sketch segments,
the same carriers as the cap rims, each the last row of the slab wall
below and the first of the wall above; each strut is one straight
boundary column per slab. A junction the two walls' nets hold value for
value, a strut or a line rim, is stated as that row of both (D2's
structural selector), so its certificate reads the walls' contact along
it. A junction is stated in the wall below or beside it, and recorded
with why (`Lofted::one_wall_junctions`), in five cases: the nets hold it
in other weights; a wall collapses a side it ends on; it is an arc rim;
the walls' contact turns along it, or is no crossing the reader reads;
the reader decides no contact class along it. Each is read on the value channel, so a dual or symbolic
build states its junctions as its base does. A rim on a
row the other sections' joints refine is one rational-quadratic span at
end weights that are not one value, which the arc rim's image states.
Slab walls lie on distinct spline surfaces, which no merge glues (a spline pair is
outside the carrier ladder's inventory), so a translated polygon's slab
walls stay distinct though coplanar. At v-degree 2 or more one wall
spans every section, its sections interior knots of a smooth net.

## The exact path sweep

`path_sweep` carries a profile rigidly along a planar chain of legs
written in the section's own coordinates: a line leg is an extrude
along the station's normal, and a turn a partial revolve about an axis
in the station's plane (an arc leg's axis through its centre; a
corner's through the path, an arc of radius zero). The body is one
Euler construction: one start lamina, then per slab an extrude's or a
partial revolve's struts and walls swept from the ring the previous
slab left, and one end cap. No joint face is minted and nothing is
glued. Consecutive line legs are one slab, and so are consecutive turns
about one axis, so no two walls of consecutive slabs share a curved
surface.

Walls collapse into runs along the path as they do around the section.
A line segment sweeps a plane on a line leg and, perpendicular to a
turn's axis, a plane annulus on the turn; two such walls of consecutive
slabs both hold the segment and the station's normal, so they are one
plane, and the sweep never splits the first off: the next slab's wall
closes the stretch it left in the seed face. Every other joint between
slabs is G1, the two walls sharing the station's normal as a tangent.
On a turn the joint is a meridian of its wall, off the axis of a torus
or a cone, where the tangent jet certificate's drift has no argument;
the joint is the near row of the later wall's chart and the far row of
the earlier one's by construction, and is stated as that shared row,
whose certificate reads the contact class over the whole row. The
module docs (`crates/sweep/src/path_sweep.rs`) give the construction
step by step and what it refuses.

## The station sweep's frame `[sweep.frame]`

A station sweep (`sweep_body`) places the same section at `n` stations
sampled at uniform shares of the path's parameter, and the frame each station
takes is the author's start frame carried along the path by parallel
transport: the rotation-minimizing frame, which turns about no tangent.
The author owns the start placement and nothing else; the carry is the
kernel's one law, because Frenet's frame is undefined on a straight run
and a fixed reference direction would read the world axes.

- **The discretization is double reflection** (Wang, Jüttler, Zheng
  and Liu, "Computation of Rotation Minimizing Frames", ACM TOG 2008).
  The step from station `i` to `i + 1` reflects in the plane normal to
  the chord `pᵢ₊₁ − pᵢ`, then in the plane that carries the reflected
  tangent onto `tᵢ₊₁`. Its error is fourth order in the step: on a
  helix of the tour coil's proportions (radius 0.14, pitch 0.08) the
  end roll after six turns is 9.2e-7 rad off the exact frame at 16
  stations a turn, 5.7e-8 at 32 and 3.5e-9 at 64.
- **The roll is chosen at `f64`, because the path is a constant of
  the model** (DESIGN `[scalars]`: what a lane scalar takes from `f64`
  is a choice, never a claim). Each station's roll is a continuous
  value that depends on none of the document's variables, so it is a
  choice; each station's frame is a claim, so every lane builds it. The
  carry runs once at `f64` and chooses each station's roll as a
  reference vector; every scalar lane mints each station's frame from
  the path's tangent read at that scalar and that vector, and composes
  it onto its own start plane. So nothing claims where the `f64` step's
  turn lands: the frame's axis is the tangent read at the lane, aimed
  verbatim, and the step's rounding reaches only the roll it chooses.
  The step's turn is therefore a selection (`[scalars]`: a choice,
  never a claim): no claim consumes its lever, so it owes no
  rounding-reach band under the geom-core README's "Float rounding",
  and it decides the least turn's pole alone
  (`RigidMotion::least_turn_selected`, its lever the session box's).
  Station 0 is the start plane itself. A station on one span, straight by its data, with its predecessor is
  still where its tangent is checked at the lane scalar to be its
  predecessor's: it reuses its predecessor's rotation, one expression,
  and every other station is minted alone. A station's tangent is the
  path's derivative read through its hodograph, at `f64` and at every
  lane alike, so a frame minted at a point path is about 3.3e-14 wide,
  75–150 ulps of its order-1 coordinates. A path held at a lane
  scalar has a roll that depends on the variables, and the selection no
  longer stands
  (`work/onehome/a-path-held-at-a-lane-scalar-owes-a-roll-that-follows-it.md`).
- **The pivot is the path's start point `p₀`.** Station `i` is the
  start frame turned about `p₀` by the carried rotation `Cᵢ`, then
  moved onto the path: its origin is `pᵢ + Cᵢ·(o − p₀)` for `o` the
  start frame's origin, so where the sketch origin sits does not
  change the body.
- **A step refuses where it has no reflection.** Coincident stations
  have no chord (`SkinError::PathStationsCoincide`). Where the path
  folds back across the chord between two stations — the arrival
  tangent is the departure tangent mirrored in the plane normal to the
  chord, so the path leaves along the chord and comes back against it
  — the reflected tangent is opposed to the next one and the second
  reflection has no plane (`SkinError::PathFoldsBack`). A smooth fold
  sweeps with more stations; a kink that doubles back on itself (a
  hairpin corner) refuses at every station count, and only smoothing
  it cures it. Each is decided under the band, with its in-band twin
  `SkinError::PathUndecided`. A station whose frame has no roll at the
  lane scalar (its reference along its tangent read there) refuses as
  `SkinError::PathRollAlongTangent`, its in-band twin
  `SkinError::PathUndecided` naming the roll. A path whose end tangent
  is its start tangent reversed is not one of these: a planar U-turn sweeps, its
  end frame the start frame turned a half turn about the plane's
  normal, and so does a semicircle between two stations.
- **A section sits at its station's path parameter**: station `i` at
  `v = i / (n − 1)`, which no spelling of the profile and no roll of
  the start frame enters. The path parameter is not arc length on a
  rational path, and the skin's fit pays for it: the quarter-arc elbow
  (`sweep::test_support`, a rational quarter circle, 9 stations) falls
  1.03e-5 short of its Pappus volume, where stations at its chord
  lengths fell 3.8e-6 short.

What the law makes of a path is physics, not a choice per path: on a
planar path the frame turns only about the plane's normal, and closes
on a closed one; on a helix of angle `α` the section rolls against the
helix's axis by `2π·sin α` a turn — a rod bent without twist — about
196° over the tour coil's six turns. A section held to a direction
(a spring whose wire keeps a face toward its axis) is a frame held to
something other than the path, which is placement vocabulary and not
this law.

## Blend vocabulary (BLEND-VOCAB-DESIGN V1–V4)

The fillet and the chamfer are one request over the same bodies, judged
by the same predicates and carved by the same surgery; only the band
differs. They share one error type; these decisions say how a shared
refusal names the verb that raised it.

**V1 — the verb crosses as one wrapper at the door.** `fillet_edges`
and `chamfer_edges` return `Result<Blended, BlendRefusal>`, where
`BlendRefusal { verb: BlendKind, error: BlendError }` is minted once by
the door's `map_err` and nowhere below. The recipe layer's
`NodeErrorKind::Blend { verb, error }` (`crates/editor-core/src/eval/`)
is the same wrapper one layer up, filled from `BlendRefusal::verb`. One
discrimination point per layer: no verb field on the variants, no
per-verb enum.

**V2 — inner prose is verb-neutral; the wrapper supplies the verb.**
`BlendError`'s `Display` and the shared `FILLET3_*_RECOURSE` constants
never name a verb; `BlendRefusal`'s `Display` prefixes `"fillet: "` or
`"chamfer: "`. A recourse is a claim about a second request, so every
shared sentence is true under both verbs; a door one verb lacks is
conditioned in the sentence without naming either verb (the
closed-chain clause of `FILLET3_ASSEMBLY_RECOURSE` says a whole rim
carves "where the verb's arms cover it"). Ball-only arms keep ball language because no
chamfer run reaches them: `RadiusHeadroom` and `SpineIrregular` are
metered only when `run_battery_for` sees `BlendKind::Fillet`, and
`SpineUnsupported` sits behind the chamfer's early return
`ChamferArmUnsupported`.

**V3 — the shared machinery is blend-named; per-verb doors are thin.**
The module is `sweep::blend` (`BlendRequest`, `BlendError`,
`BlendNaming`, `blend::surgery::blend_surgery`); `sweep::fillet` and
`sweep::chamfer` re-export their door and result alias and nothing
else; ball-specific identifiers (`corner_ball`, spine and torus
language) keep their names. The battery's decisions are the closed
`BlendDecision`, which both verbs meter under. Two fences stay
fillet-named on purpose: the persisted `RoleSeg`/`RimSupport` role vocabulary
in `crates/editor-core/src/names/`, and `OpGroup::Fillet` there, whose
name under-describes what it groups (the chamfer reuses the same roles;
the minting node tells the two apart).

**V4 — no parallel enum.** There is no `ChamferError`; minting one is
not an admissible way to discriminate the verbs.

Settled choices: "edge blend" is the neutral generic noun; `Blended<T>`
is the one result type of both doors, `Filleted<T>` and `Chamfered<T>` its call-site aliases.

**The chamfer's arm table.** Two rows, each the fillet's carve with
the chamfer's band in the ball's place:

| support pair | band | trimlines | carved by |
|---|---|---|---|
| plane–plane | plane strip (`arms::chamfer_strip`) | two lines | the open chain's corners, mitres and cut-offs |
| cylinder–plane, square to the axis, meeting in a circle | cone frustum (`arms::chamfer_frustum`) | two circles | the closed-rim walks: ladder, seam-split and one-edge annulus; between two junctions, the mixed rim and the open band |

Every other pair refuses `ChamferArmUnsupported`. The frustum's feet
are the strip's, read in the meridian sheet: the plane's one setback off the
rim radially, the cylinder's one setback along the axis. Its
generator is the segment between them, its half-angle a quarter
turn's half at equal setbacks, and the plane–cylinder pair is decided
coaxial under `BlendDecision::SupportCoaxiality` as the fillet's curved
rows are. The band crosses its supports at a definite angle, so its
trims are described as plain intersections, as the strip's are; its
slit is the generator through the closure crossing, described as the
cone's seam; and its sense bit is derived, the cone's chart normal
being radially outward whichever side the material is
(`arms::frustum_rim_side`: the rim lies on the chart normal's side of
the generator exactly when the chart normal is outward on a convex
rim).
The walks, the ring meters, the reach (the triangle of the rim and its
feet revolved) and the birth records are the torus band's, so a
bore's mouth and its far rim, a boss's top and foot and a
counterbore's step carve as the fillet's rims do, at
`ΔV = ∓π·s²·(R ± s/3)` (`band_chamfer_frustum`), and a ring and an
outer rim on one host ask for sequential calls as the fillet's do. A
rounded outline's arc between its lines is a frustum link between two
junctions, where its band meets each strip along the generator between
their common feet (the junction, below), so the outline chamfers whole,
closed or open, through the fillet's mixed-rim and open-band walks.
Each band face's sense is its own link's: a strip's is outward by
derivation and a frustum's is read off its rim side, so one chain
carries both (`link_sense` in `surgery::blend_surgery`).

## Fillet arms and the seam vertex (ARMS3-DESIGN A3-1…A3-3)

**A3-1 — the sphere×sphere arm is a row of the coaxial family.** Two
spheres on distinct centres always meet in a circle whose axis is the
line through the centres, so the pair is coaxial by construction and
`BlendDecision::SupportCoaxiality` is zero there rather than measured.
`coaxial_arm` maps `(Sphere, Sphere)` to `BlendArm::SphereSphereTorus`;
the centre is the crossing of the two offset circles in the meridian
sheet through the rim (`Meridian::trace`), material sides read from
each face's stored sense bit folded with the chain's convexity verdict
(the ball rests on the material side of each support on a convex
chain and in the void on a concave one — S10/S11, the one fold every
arm spells, `plane_plane_blend`'s `signed` its precedent). A
tangential pair poisons the spine radius and escalates at predicate 3
(`spine_regularity`). The band carves on either material side: a
lentil's convex equator loses material to it, a two-sphere snowman's
waist gains it, through one surgery.

**A requested smooth edge is left as it is.** Predicate 5 reads each
requested edge's wedge whole through the kernel's one edge-wedge door,
`topo::edge_wedge` (the fold tier 3 accepts a body by): a crease,
convex or concave, or faces that meet smoothly, read for their material
side. Smooth with the outward normals aligned is a smooth seam, wedge π (a bore's straight cut between its two
half-cylinders, a chart seam, a profile fillet's tangent join): a ball
resting on both faces touches them along the edge itself, so the blend
of that edge is the edge, and requesting it is a silent no-op. The
battery leaves it out of every chain and the request reads without it
from there on, so the result is the same request's with that edge left
out; a request every edge of which is smooth returns the operand as it
is, key for key.

**A knife edge is filleted where its ball is defined.** Smooth with the
normals opposed is a cusp (wedge 0) or slit (wedge 2π), and its side is
the jet's question, not the dihedral's: the same fold reads the
relative transverse curvature signed into the plus face's outward frame
(`geom_brep::material_kappa_rel`) under `WedgeRead::CuspSide` at every
station. A cusp's ball rests in the
material crescent between the supports, the side a convex edge's takes;
a slit's rests in the void crescent, as a concave edge's does; and the
link carries that convexity, so every later predicate reads it as it
reads any other edge's. The ball's centre is where the supports'
`r`-offsets cross away from the edge, which the curved arms' sheet
reduction already computes, except for its choice between the two
crossings: the rim branch keeps the one that returns the rim as
`r → 0`, and at a knife the rim lies on the line of centres (or the
line runs along the circle), so that selector reads an exact zero.
There `arms::Branch::Knife` keeps the crossing on the side both faces
leave the edge by, the `he_plus` face's inward unit (`arms::inward_unit`,
read off the traversal). `BlendDecision::KnifeRoom` decides first that the
crossing exists — the offset traces' secant margin, in meters: two
tubes kissing externally always have room, a lune between internally
tangent cylinders has it while `r < R_big − R_small` — and a radius
past it refuses `BlendError::KnifeEdge { refusal: KnifeRefusal::NoRoom }`.
A ball that exists but whose band leaves its supports is the face
clearance, ring and reach meters' to refuse, as on any other edge. The
chamfer reaches no knife refusal of its own: its arms are plane–plane
and a cylinder meeting a plane in a circle, a knife's supports are
never either on a valid body, and a knife meets
`ChamferArmUnsupported` as any other curved pair does.

**A blend site is an edge or a recorded line contact.** A request names
where two faces meet by one key, `blend::Meet`: an edge, or a contact
record of the operand (`topo::Contact`) whose two cells, on two pieces
of material or on one piece and itself, touch along a line. The
battery lowers a contact to one `Link` per void crescent at the line
(`blend::contact`), each keyed by the contact and which crescent
(`blend::Crescent`), the two held as a pair and joined to no other
link. Its supports are the faces that
bound the crescent on either side: the side's face, or of an edge on
the line the face of its seam that leaves the line toward the crescent.
Its ends are the contact's two end records. Where both pieces stop,
the record is the touch of its sides' boundary cells where the line
leaves them, each running into one plane cap per side, square to the
line. Where one piece stops and the other runs on (pieces of unequal
length, or offset along the line), it is the touch of the stopping
side's boundary cell with the running side's own face, and the end has
the one cap, the stopping piece's: the band ends where that cap meets
the other piece's wall. The two caps of an end are one plane
by geometry, not by surface key: predicate 6 decides, in one reading
per end, the two caps' distances from the touch and their tilts off
square levered at the farther cap's reach from it, summed where the
caps lie on two stored planes and the larger where they lie on one
(`BlendDecision::ContactCapsOnePlane`), so every point of either cap lies
within the band of the other's plane, and of the one plane square to
the line through the touch. A one-cap end is that reading with its one
cap, levered at the farther of the cap's reach and the running wall
face's: the trim across the wall reaches no farther than the face, so
the wall's whole reach is a conservative bound on it. A union
that left them on two coplanar stored planes builds as one that left
them on one, and caps that are not one plane over their extent refuse.
A side's sheet is smooth (a face, or
a seam of one surface), so the touch is tangent and each crescent is a
slit's, read by the knife's arm and room (`BlendDecision::KnifeRoom`); the
chamfer meets `ChamferArmUnsupported` there as at every knife.
Predicates 1 and 3 read the link along its line, and predicate 6 decides
each cap square to it (`BlendDecision::CapTransverse`). Predicate 2's reach
reads a contact's link as a straight link's (`reach::straight_reach`),
its window between the line's two end points and capped by the plane its
caps share; the two crescents read as one chain, so neither meters the
other's band, and a feature wholly inside a contact's band refuses, since
it has no crease to consume one along. A contact's link is typed by its
site (`Link<T, B, ContactSite<T>>`), so no edge-only stage takes it. The
carve (`open::contact`) folds the two solids into one, cuts each
support's strip along its trimlines, joins the two caps across the line
(a cross-shell `kfmrh` that keeps the cap whose touch lies on one of
its rings, carries every ring of the cap that goes, and restates that
cap's rims on the plane of the cap that stays, then each end arc
an `mekr` or `mef`; where one piece runs on past an end, a trim
across its wall square to the line, a line on a plane wall and on a
cylinder the arc between its feet that passes the touch, bounds the one cap there, the piece of the wall's strip
beside it joining that cap, or, for a piece running on past both ends, the band's outline
drawn in the cap and the wall keeping the rest of its strip as a ring),
merges the
strips and end slivers into one annulus and splits it into the two
bands; the piece sort at finish counts the solids. A foot is sought on
the rim of every face on its support's surface facing the same way, so
a seam between the line and a foot does not decide the build (a seam
at a foot, and a seam whose merge would carry another contact's record
the census cannot read, refuse typed). The rim also splits at
the touch, so each side of each cut is told structurally: a trimline's
new face is the run that leaves its foot along the cap's cycle toward
the touch before the other crescent's foot, an end arc's the run that
holds a touch vertex. Making a support one face again across an edge
another contact's record holds carries that record onto the merged
face, as the coplanar merge does. A self-touching cap's two faces
are told apart by `BlendDecision::ContactCapRing`, each loop's turn about the
cap's plane read as a length (twice its area over its length). The contact's cells and its
end records' cells are read as removed in the source, so the carry
consumes those records. A transverse touch, an oblique or curved cap, a
touch that is not straight, a contact without two recorded ends or one
running on past an end along a seam of its piece, a contact sharing a
piece with another meet in the same request, a foot on a seam of its
rim, a seam of a running wall between the line and a foot of the trim
across it (`BlendDecision::RingClearance`), and a carried record the census cannot read on
the merged face refuse `BlendError::ContactUnbuilt`. A requested edge that lies on a contact is
still a seam of its own solid, and its blend is the identity.

**A rim's ball is decided to exist before any arm reads it.** At a
rim the ball's centre is the crossing of the supports' `r`-offsets that
returns the rim as `r → 0`, and past some radius the offsets do not
cross: a ball inside a sphere and resting on the plane through its
centre has no path along the rim past half the sphere's radius, and
two convex spheres' offsets part once the ball outgrows the lens
between them. `BlendDecision::BallRoom` decides the crossing when the link
resolves, on the offsets' room in meters, each offset's radius signed
by the ball's side (`arms::plane_sphere_room` for the plane–sphere
arm; `arms::offset_room` in the sheet, the knife's margin too, where
two straight traces cross at every radius of a definite wedge and are
not asked), and a radius past it refuses `BlendError::BallDoesNotFit`.
The decision mints the token the battery calls those arms with, so no
arm takes the root of a negative number, and no later predicate — the
clearance screen above all — is handed the poison such a root would
carry. It is the knife's question asked of the other crossing; the
two keep their own names and refusals because a knife's ball rests in
the crescent its tangent faces open, and a rim's rolls in a wedge.

**A3-2 — a valence-4 seam vertex is not a corner.** Where a chart seam
(the `u = 0` meridian of a revolved wall) crosses an otherwise smooth
latitude rim, the vertex has valence four: the rim's two ends there
(one closed edge's, or two arcs') carrying one support pair, and two
co-surface seam meridians with dihedral zero. The
surface is smooth through it, with no wedge and no ball-rest
configuration, so no end rule applies. A chain ending there refuses
`BlendError::UnbuiltEnd(UnbuiltEnd::Seam { vertex })`, whose recourse is
the tag's own (`UnbuiltEnd::recourse`), so a payload cannot disagree
with its text. `battery::is_seam_vertex`
reads pure incidence, never convexity, which fixes the rule: **a
recourse must be true at every site its tag can fire**.
`FILLET3_SEAM_VERTEX_RECOURSE` therefore names the REQUEST (ask for the
rim whole, every arc the seam split it into), and the closed-rim
surgery serves it on either material side: it takes that multi-link
closed chain as one annulus (`AnnulusRim::crossings`, one
`AnnulusSeam` per arc, each side's support several faces of one
surface), removing material on a convex rim and adding it on a concave
one, so the sentence conditions on nothing. A pole-touching body with
merged caps (`merge_coplanar_faces` — the repair every boolean consumer
runs) hosts every arc on ONE plane face, in that face's own outer
cycle. The same annulus serves that too: `resolve_rim` routes it there
on WHERE the rim sits in its host's loop structure (a ring of several
arcs is the ladder, the face's own outer cycle is this), and each crossing's host
foot is minted by the LADDER's strut (`HostFoot::Strut`) because the
merge consumed the host's seam and left the crossing TRIVALENT. The tag
does not fire at such a crossing — there is no seam there to make a
seam vertex — and the subset request that does refuse names the whole
rim, which carves. **One condition on that host, and it is what the
recourse states**: the rim is its WHOLE outer cycle. A RING of the host
is not a second condition but a clearance — the band's host trim
becomes that face's new outer boundary, so a ring carries through
exactly when the trim CONTAINS it, metered before any mutation under
`BlendDecision::RingClearance` (`blend/surgery.rs`'s ring carry-through
pass, which meters every ring of every touched support face against
every blend trimline in closed form (but a plane–plane link's
trimline, against which a ring carrying a plane–plane link's
requested edge is metered at the strip instead, and a ring it reads
wholly inside such a link's strip joins predicate 2's verdict as a
cup's mouth), every other
outer-boundary edge
of a closed rim's supports — one requested in the same call at its own
trim — against that support's trim, and every edge a cut-off leaves
on its end face, on either side, against the sliver it removes; every
edge a planar band's local carve leaves on a support's outer cycle, or
on a ring carrying a plane–plane link's requested edge, is metered
against the strip it removes under predicate 2's
`BlendDecision::FaceClearance`, the closed form of its sampled screen). A
merged cap that is an ANNULUS
therefore carves on both its rims, one call each. A full revolve's plane
wall is such a host as built: one face with no seam, a ONE-EDGE rim its
outer cycle or, at an annulus's inner circle, its ring, whose trim then
replaces that ring. Its one crossing takes the strut, and the trim is
minted so the host keeps its key (`lone_host_trim`); both rims of such
an annulus are annulus rims, and carve in one call. A CURVED single face
carrying every arc is authorable through `topo`'s `kef_describing` (a
cylinder wall merged over one seam meridian, the other restated as its
wrap edge), but each rim's two arcs then meet at a vertex nothing else
does, which tier 3 refuses at rest, so no blend door takes it
(`fillet_h5_r2_probes::a_curved_single_face_carrying_both_arcs_is_construction_state`).

**A3-3 — the genuine mid-curve run-out is named and not implemented.**
Stopping a band part-way along a smooth rim, at a station with no
vertex, has two honest shapes: a ball-cap stop (the ball at rest at the
final spine station caps the band with a sphere patch; new surgery, no
new surface kinds) and a feather-out (the radius tapers to zero toward
the station; variable-radius machinery). Neither has a constructor or a
name in the refusal vocabulary; the ball-cap is the presumptive first
pick when a consumer arrives.

**Where a straight band ends, and where it turns.** One rule: a band
ends where it meets the face it runs into. At a trivalent vertex between
planes the request decides which face that is, by how many of the
vertex's three edges it names, and every answer is exact on stored kinds
(plane, cylinder, line, circle, ellipse). Only the corner patch needs
the three edges to round one way; at a vertex where they mix, the ODD
edge being the one that rounds unlike the other two, one requested edge
and the other two alone end as below.

- *All three* — the corner patch (`BandEnd::Patch`, the band-end
  model's per-end verdict, private to the blend module): the ball at rest (a sphere octant), or the
  chamfer's plane through the three feet. Uniform convexity only; the
  mixed corner below rides on the same verdict.
- *One* — the CUT-OFF: the band ends in the end face's plane section of
  it (`BandEnd::CutOff`). A
  chamfer ends in a chord at any angle; a fillet in a circle when the
  end face is perpendicular to the edge and an ellipse otherwise,
  `BlendDecision::CapTransverse` deciding which (one kind per configuration,
  D3). The end face gains the curve and loses the sliver between the
  curve and the old vertex on either side, cut away on the convex side
  and covered by the fill on the concave side; the two unrequested
  edges end at the feet; the old vertex goes. The ruled
  band's cut-off below ends the same way at its caps.
- *Two* — the MITRE (`BandEnd::Turn`, its run-out `TurnRunOut::Mitre`, and past it `TurnRunOut::Overrun`): each
  band is cut off by the other band's support, the two regions overlap,
  and the bands meet along their intersection — a line for a chamfer, a
  planar ellipse for a fillet (two cylinders of one radius tangent to
  the shared support, whose axes therefore meet). When the two bands'
  feet on the unrequested edge L coincide, the mitre runs from the
  trimlines' crossing on the shared face down to L, and L ends there.
  For a fillet that is the isosceles trihedron: equal dihedrals at the
  two requested edges, the same fact as equal face angles at the vertex.
  A chamfer's foot lies `d / sin φ` along L, so its feet also coincide at
  supplementary face angles. Otherwise the band whose foot is further,
  `k`, is cut off past the mitre by the other band's face of L. This is
  the OVERRUN: band `k`'s own cut-off at that face (same carrier, line or
  circle or ellipse picked as for any cut-off, and same sliver), running
  from the mitre's end on the other band's trimline down to `k`'s foot on
  L. Every vertex there is trivalent, and the region that face loses
  beyond the other band's strip is metered as band `k`'s cut-off sliver
  (arm (c)). Which holds is decided on two closed-form readings, both
  per verb and both signed by which foot is further: the gap between
  the feet on L, and the overrun's chord from the mitre's end to the far
  foot, which is the one new short edge. Neither alone suffices for a
  chamfer: its chord is the gap times a ratio the corner fixes, at least
  sin φ of the near band's face angle but unbounded as the turn flattens
  toward a T, where a gap in band can carry a definite chord. Both Zero
  builds the mitre on L; both definite builds the overrun on the side
  the sign picks; anything else escalates, with a recourse that makes the
  feet meet (equal, or for a chamfer supplementary, face angles), moves
  them clearly apart (a larger setback, a more asymmetric corner), or
  requests L too for the patch. The overrun's section escalates as any
  cut-off's does: near a box corner, where the far band's cut-off face
  is tilted just off square to its axis, a fillet's ellipse stays in
  band out to `sec θ = 1 + escalate / r`, so moving the feet apart there
  hands on to that ellipse's own recourse; where the face is square the
  section is a circle and the overrun builds once the feet are apart. A fillet's overrun arc is tangent to the
  mitre at its end and to L at the far foot, so band `k`'s boundary runs
  G1 from the crossing to L. A Zero verdict is a coincidence
  decided from values, the two feet being one point, so the verdict
  records it (`BatteryVerdict::coincidences`, D10), and
  `Blended::coincidences` carries the rows to the document's coincidence
  door. No ball rests at a turn, so the mitre is G0 between the bands;
  it never competes with the patch, because the request count decides.
  Where the shared face's sector at the vertex is reflex, as for the two
  edges that round alike at a mixed vertex, the bands extend past it and
  the mitre is a join over the wedge their extensions overlap in (at
  right angles `d³/3` for a chamfer, `(5/3 − π/2)·r³` for a fillet),
  which it removes past a convex pair and fills past a concave one
  (`band_mixed_vertex`).

**A mixed corner with all three edges requested** — the odd edge the
one whose convexity differs, the pair the other two, `E` the face the
odd edge does not lie in — cuts the odd band off in `E` and runs the
pair on through a link resting on `E` and on the odd band: a fillet's
torus about the odd band's axis, centred `r` off `E`, major radius
`2r`; a chamfer's strip mitred onto the pair's strips. The rule fixes
that geometry, not a carve order, so it is carved as a corner station
in the one pass: the link is the corner's patch, on each face the odd
edge lies in its foot is where that face's two trimlines cross, and on
`E` each pair band's trimline ends at its own foot, the link's arc on
`E` running between the two, so `E` takes two struts and that arc and
the fusion four struts. The patch meets each band along that band's
section, a row of both charts. It builds where every link is
plane–plane and `E` is square to the odd edge (`BlendDecision::CapTransverse`
decides it, as for `cap_transverse`'s circle). An oblique `E` refuses
`ObliqueMixedCorner { vertex, odd, margin }`, carrying the lean that
decision read, for either verb (the fillet's link would be a canal surface, the
chamfer's is not built:
`work/band/an-all-three-mixed-corner-chamfer-at-an-oblique-shared-face-refuses.md`),
outside `UnbuiltEnd`, since the pair's chain through the corner is a
link, not an end. A link at the corner not between two planes refuses
the chain frontier, `UnsupportedChain`, on the link the open-chain door
refuses when it is requested alone, in that door's own words: the door's
one test (`admit::open_link`) is called on the corner's links. Such a
link always exists, a curved face bounding two of the three edges and at
most one of them lying on a ruling. Each link's feet at the corner are
metered in order against its other end's along its trimlines, as a
junction's are (`junction::feet_clear`): a pair edge too short for the
corner's feet and a turn's at its far end refuses there. An odd edge
shorter than the size is refused before that by the support screen
(`FaceClearanceUncertified`), the pair's trimlines standing `r` up the
faces it lies in. The reach meters the corner by its own patch
(`reach::mixed_corner_reach`, the reach section above), so an odd edge
`0.25` long, a pair edge `0.2` long, an arm `0.15` thick or an inset
boss `0.25` tall chamfers and fillets at `0.1`, and a feature entering
the patch by `100ε` refuses while one `100ε` clear of it builds
(`band_mixed_corner_reach`). The bracket of the row, a plate with a
boss flush with one side, fillets all round, and without its bore
chamfers all round, each at its closed form (`band_mixed_corner`), up
to `0.249`. At `0.25` the plate's top and bottom bands' trimlines touch
on its `0.5` sides (margin `0`), and from just above they cross. Naming: the patch is `CornerFace { vertex }`,
the three sections `EndArc { vertex, edge }`, the feet on the odd
edge's faces `FootVertex`, the arc on `E` `TrimEdge` of the odd edge on
`E`, and the two feet on `E` `HostFoot { vertex, edge }`, keyed by the
pair edge whose band ends there.

**A mixed corner's odd edge with one pair edge** chamfers: the pair
strip is cut off in the odd strip's plane, and the odd strip in `E`.
It is the turn's overrun, the odd band the far one: the pair band's
trimline on `E` crosses the third edge's line behind the vertex, so the
odd band's foot on the third edge is the further, the mitre lies in the
odd strip's plane, and the odd strip's face runs on past the shared face
to the pair strip's foot on `E`, a coplanar triangle, its cut-off chord
in `E` one edge from that foot to the third edge. At plan angle `φ`,
`t = tan(φ/2)`, the odd edge `L` and the pair edge `Y` long, each other
end square, the flush corner changes the volume by
`(s²/2)(L·sin φ − Y) + (s³/2)(1 + t/3)` and the inset by its negation
(`band_mixed_corner_odd_plus_one`). It is admitted by the all-three
corner's reading of `E` (`mixed_corner_square`), so an oblique `E`
refuses `ObliqueMixedCorner`. A curved link at the corner refuses typed:
two of the corner's three edges bound its curved face, so the request
names one of them, and a pair naming the third refuses
`ChamferArmUnsupported`, the curved link with the straight one
`ChainNotG1`, the two meeting at an angle. The pair band's
reach ends in the odd strip's plane, where its material does, not in
the third face's plane as a uniform turn's does
(`band_mixed_corner_reach::the_odd_plus_one_turn_meters_its_pair_strip_from_the_odd_strips_plane`).
The pair band's
foot on `E` stands `s(1 + t)` along the pair edge, past its crossing on
the shared face, so its trimline there is metered in order against the
far end's (`junction::feet_clear`, which reads a turn's foot as a
junction's): at size `0.1` on a square corner a pair edge `0.19` long
refuses as its feet cross, and one under `s` long, or an odd edge under
`s`, as a foot lands inside a face. The fillet refuses, as above.
Naming is the turn's: `Mitre { vertex }`, `TurnFoot { vertex }`, the
overrun's `EndArc` and its `FootVertex` on `E`.

Chain G1 (predicate 4) is a classifier at a junction of two plane–plane
links: Zero, one band through the junction; definite, two chain ends at a
turn; sliver, escalated. Tangency is what lets one band run through a
junction, not a condition on the request. It keeps its name and its
place in the order, and still refuses at a junction involving a curved
link where it reads a definite turn. Where a tangent junction joins
links on two support pairs (a line into an arc of a rounded outline)
it reads the BANDS as well: the two links' bands at the junction share
one section. Two balls' margin is the distance between their section
centres; two chamfers' the larger distance between their feet on one
support, on the face they share and on their two others
(`battery::feet_apart`). Zero is a section the two bands share and meet
G1 along, the ball's circle or the generator between the feet;
definite is supports creasing there, refused `UnsupportedChain`; in
band, escalated.

**A closed chain of mixed links** — a rounded outline's lines and arcs,
a cylinder band over each line and a torus band over each arc, or a
chamfer's strip over each line and frustum over each arc — is
carved on the one face its links share, whose whole cycle (outer or a
ring) it is, as the annulus rim is: at each junction the edge between
the two mates splits at the mate foot, a strut reaches the host foot,
each link's trims are cut and its arc excised, and the strut's `kev`
re-bases the split piece into the SECTION between the two feet: the
ball's circle, or the chamfer's generator. Each link keeps its own band
face, except that links joined across a cut share one (below). The
section is described as the shared row of the two bands' charts (a cylinder's transverse circle, a torus's meridian; a strip's
line, a cone's generator, along which the strip is the cone's tangent
plane; `geom_brep::analytic_shared_row`); a section whose row does not
certify at the scalar refuses `UnsupportedGeometry` at its link. At
`Interval` at ε = 1e-12 a chamfered rounded outline refuses by more than
one route: its sections' rows do not admit, or a contact edge's
certificate escalates first, its carrier's residual on a band or its
cone's rung-3 reading
(`work/band/every-mixed-rims-section-escalates-its-touch-reading-at-interval-at-eps-1e-12.md`);
so does a section beside its frustum's apex, a setback within `1e-4` of
the arc's radius, at `Interval` at ε = 1e-9
(`work/band/a-chamfer-section-beside-its-frustums-apex-does-not-admit-at-interval.md`). Each link's
strip is read within its own window, the slab between a straight
link's end normals or an arc's wedges (the union of its pieces', each
under a half turn), by the support-boundary meter and
by the reach. The meter clips a line or circle piece to each window's
half-planes, a circle's to the arcs `φ ± acos(−k/A)`, and reads the
level over the parts inside, each connected, so a piece that only
passes the window's edges (a disc's wide arc, a hole's trim circle
beside a corner) clears, and one whose part inside meets the strip
refuses at that part's depth. A piece that may only graze a window's
edge within the band is a touch, and escalates `RingClearance` only
where it decides the read: where every definite reading on the face
clears and the touch does not. Two links of one chain, closed or open, joined along it by
links turning less than a half turn are not a clearance pair of the
battery's support screen, their windows lying on either side of that
run (which holds while every arc's radius exceeds twice the ball's, the
spine bound predicate 3 enforces, and a frustum's plane trim stays off
its axis, `R > s`, the bound the clearance screen reads for the chamfer). On an open chain, an edge at either
end that the chain does not hold (an end face's rim) is no screen pair
either with each link the run to that end turns less than a half turn
from: the plan meters it against those links' strips in closed form,
each within its own window (arms (d) and (e) of the ring carry-through
pass). A convex rim removes, and a concave
one adds, the section `r²(1 − π/4)` along the path its centroid takes,
the chamfer's triangle `s²/2` likewise (`band_closed_mixed_chain`,
`band_closed_mixed_chain_shapes`). A mate's rings stay on the mate the trim
shrinks, each metered against its link's strip (a cross-drilled wall
keeps its bore), and a ladder rim on the shared face (a round hole
through the plate) carves in the same call, in either carve order
(`band_mixed_rim_shared_supports`), a hole beside a corner arc
included. An annulus rim sharing a support
with a mixed rim refuses `UnsupportedChain` with the sequential
recourse
(`work/band/an-annulus-rim-around-a-mixed-rim-refuses-in-one-call.md`).
A support is its stored surface record, and one junction verdict
(`battery::SupportPairs`) says whether two consecutive links lie on one
support pair or two; predicate 4's band reading, the closed and open
doors (`junction::admit_chain`, over `junction::admit`) and the reach's
sections all read it, and the
shape (`junction::shape`) is read for both: two faces with a host
between them. Two consecutive links on one support pair inside such a
chain, on two faces of one record, put the band across the cut between
them, at rest a curved record's period cut, and the band carries on
through it as the annulus's crosses its seams: the strut's `kev`
re-bases the split mate piece into the cut and a `kef` of that piece
merges the two links' band sectors (`junction::carry_through`, the
annulus's move too), so a run of links across cuts is ONE band face,
its surface charted once and seamed opposite the run's middle
(`junction::band_chart`) and named among the `bands` by the run's
edges (`junction::name_run`, `band_mixed_chain_across_a_cut`); a
crossing is a junction with no section. Both carves pass a junction by
its passage through one dispatch (`junction::pass`). On the same two faces (a
pinch) the links refuse `UnsupportedChain`, as does a chain sharing no
one face. The section is named `BandSection { vertex }`, after the
junction vertex it replaces.

**An open chain of mixed links** — a run of an outline's lines and arcs
ending at cut-offs, turns or corners — is carved by the planar band
below, a junction being one more station of each support beside the
corner, the cut-off and the turn: on the face its two links
share, a plane, a strut out to the host foot; on each link's other
support, the foot on the edge between the two, split there. Each link
keeps its own band face, a torus or frustum link's trims are its
circles, and the junction's moves are the closed rim's, one home for
both carves (`blend/junction.rs`); a run across cuts keeps one band
face, as on the closed rim. A torus or frustum link is carved
only between two junctions; a torus at an end refuses
`UnsupportedChain`, since its cut-off is a circle only in a plane
through its axis
(`work/band/an-end-torus-link-cut-off-in-its-meridian-plane-is-unbuilt.md`),
and so does a frustum, predicate 6 asking the open-chain door's own test
(`admit::open_link`) of a link that is neither plane–plane nor ruled
before it reads a corner at its end.
A straight link's two ends put their feet on each trimline in order,
metered before any mutation under `BlendDecision::CutOffFeet` where one is a
junction. A torus or frustum link's strips are metered within its own window, as a
mixed rim's link is. Two consecutive links on one support pair meet
as inside a closed mixed chain: across the cut between two faces of
one surface the band carries on as one face (`junction::carry_through`),
and on the same two faces (a pinch) they refuse `UnsupportedChain`. A
request that stops where its edge runs on smoothly into one it does not
name refuses `UnbuiltEnd::RunOut` at the battery, whatever the arm of the
link that stops there, its recourse naming the whole smooth run
(`work/band/a-smooth-outline-filleted-in-part-stops-at-a-tangent-junction.md`).
The teardrop's rim, which turns once, the L-plate's rounded corner run
and a notch's rounded floor build at Pappus by pieces under both verbs
(`band_open_mixed_chain`). The planar band carves locally, as the ruled band does: the end
face's rim edges split at the feet, the end curve `mef`'d across it, one
trimline per support; at a turn, L split at its foot, a strut out to the
trimlines' crossing on the shared face, and the mitre `mef`'d across one
band, the triangle it cuts off folded into the other. At an overrun L is
split at the far band's foot, the far band's cut-off `mev`'d from there
out to the mitre's end on the near band's face, and the mitre `mef`'d
across the near band, the quadrilateral it cuts off (the triangle and
the overrun) folded into the far one. A
convex cut-off takes a through-feature wholly inside the material it
removes, between its two end faces, as the ruled cut-off does
(predicate 2, above, and the ruled cut-off, below), under both verbs,
and a concave cut-off between two end walls absorbs a bar between
them wholly inside the material it fills, its cycles buried with the
walls' slivers, at `ΔV = +(A − A_bar)·L`
(`band_concave_bar::a_bar_inside_a_concave_bands_fill_is_absorbed_at_every_lean`).
A cup on one end face goes the same way: a blind bore at
`ΔV = −(A·L − V_bore)`, a pin at `ΔV = +(A·L − V_pin)`, an undercut or
a headed pin whose head stands off the end face included
(`band_one_cycle_members`). A cup's face that meets the end face is
read through the mouth: a plane or a cylinder (a countersunk, conical
mouth refuses as a bound), charged under the fillet its lines' slack
and, ruled, its box's diagonal times its lean off the spine, so a cup
leaning more than its depth pays refuses as a bound
(`band_one_cycle_members::a_leaning_blind_bore_goes_where_its_lean_is_paid`).
A cup with a handle, or one feature with two mouths on one cap,
refuses `WhollyInside`: the carve takes a disk on one cap or an
annulus between two
(`band_one_cycle_members::a_cup_with_a_handle_and_a_u_tube_refuse_wholly_inside`).
The fillet's sliver is the ruled cut-off's, between the arc and the
old vertex; the chamfer's is the triangle of the old vertex and the
two feet, and a cycle lies inside it when each of its edges stays
inside each of the three sides, its depth the least of those
clearances (`CapSliver`'s triangle; a point past a side is a witness
outside it). A bore or a square slot along the edge whose rings lie
inside each end face's sliver goes at `ΔV = −(A − A_feature)·L`, at a
perpendicular end face and at oblique ones, and its wall's name
resolves `Vanished` on the blend's clearance flip after a size edit
puts it inside
(`band_planar_consume::a_bore_inside_the_planar_bands_sliver_goes_with_it_at_every_lean`,
`edit_planar_carve::a_bore_a_size_edit_puts_inside_a_planar_sliver_vanishes_on_the_blends_verdict`).
A feature through a turn's overrun is not taken: the overrun's sliver is read through the far band's
triangle, a bound larger than the overrun, so its wall refuses as a
bound
(`band_turn_overrun_chamfer::a_slot_through_the_overrun_is_never_consumed`).
Nor is a void inside the union of a mitre's two bands: "wholly inside"
is read band by band, against each band's uncut prism rather than its
mitre-cut region, so a void inside both prisms refuses `WhollyInside`
(`band_planar_mitre::a_void_straddling_the_mitre_inside_both_prisms_refuses_wholly_inside`)
and one inside only their union crosses each and refuses as a crossing
(`band_planar_mitre::an_l_void_inside_only_a_mitres_union_refuses_as_a_crossing`).

The battery's other Zero verdicts are coincidences decided from values
too, and record the same way: a junction chain G1 reads tangent is a
`Tangent` row between its two links' edges, arriving then leaving, and
a curved pair's `BlendDecision::SupportCoaxiality` is a row between its two
supports: `Coaxial` for the axis a torus band is minted on, `CoRuled`
for the ruling a cylinder band is. A self-closed
link's own seam is one cell, not two, and records nothing.

What still refuses is one typed refusal, `BlendError::UnbuiltEnd`, whose
tag says why and carries only its own site: a request that stops where
its edge runs on smoothly into one it does not name, its end face
tangent to the band's support (`RunOut`, naming that edge, which the
recourse asks to add; read before any other end); a curved end face
(`CurvedEndFace`: a fillet against a cylinder meets it in a quartic
with no stored carrier); a foot that lands inside a support rather
than on a rim edge (`FootInsideAFace`: a band running into a wall or a
step, and the inner corner of an L-shaped rim, where the shared face's
sector is reflex); two band ends whose feet along one edge cross or
coincide (`FeetCross`, naming that edge: two cut-offs on one rim, or a
straight link too short for its two ends), metered before any mutation
by `BlendDecision::CutOffFeet` (feet apart only within the band escalate);
an overrun's far foot past L's far end, as for any cut-off, and an
overrun whose near requested edge ends before band `k`'s trimline on
the shared face reaches it, the other foot of `k`'s sliver landing
inside a face (a short near edge at an obtuse shared-face angle, which
refuses where the overrun itself fits), each `FootInsideAFace`; an end
vertex of valence other than three (`Valence`), a trihedron with
dependent normals (`DependentNormals`), a chart seam (`Seam`) and an
end whose neighbour does not resolve as a link (`Indeterminate`). A
vertex whose three edges do not round one way refuses the fillet's
`RunOut` where the request names its odd edge together with one other
of its edges, naming the pair edge it leaves out and the odd edge with
its convexity, and for good: the other edge's band would have to stop
where that edge runs smoothly into the odd band's cut-off arc. The chamfer builds there
as a turn (below).

Naming: the cut-off curve is `EndArc { vertex, edge }` and the feet
`FootVertex { vertex, support }`, as the ruled cut-off names them; the
trimlines' crossing at a turn is `FootVertex { vertex, shared support }`.
A turn adds two roles, keyed by the vertex the bands end at — a
trivalent vertex has at most one turn, and the request fixes its edges:
`Mitre { vertex }` for the edge where the bands meet, and
`TurnFoot { vertex }` for the point where L ends, one name whether the
feet coincide or not. Where they stand apart the extra curve is that
band's `EndArc` and its end `FootVertex`; both resolve
`Vanished` when the feet coincide, and an edit that carries the corner
across a coincidence moves them to the other band. Where the feet
coincide the turn foot has four edges, so blending L in a later call
refuses. At an overrun the turn foot is trivalent and L's later band
ends in band `k`'s face: a chamfer's is a plane, and it builds only
where L's foot lands on the overrun edge, which takes a much smaller
second setback; a fillet's is a cylinder tangent to L's support, so L
runs on there smoothly into the overrun arc and refuses as a tangent run
requested in part (`PARTIAL_TANGENT_RUN`). Every such
refusal's recourse is to request L in the same call, which builds the
patch.

**What IS built beside it is a different termination — the ruled
band's TRANSVERSE CUT-OFF (FILLET-H7, Ev's ruling on PR 1736).** A
ruled link (`CylinderPlaneCylinder`, `CylinderCylinderCylinder`: a
cylinder band about a straight spine, both trimlines lines along the
ruling) ends where its supports do, at a vertex whose two unrequested
edges lie in one plane face — a cut-off (`BandEnd::CutOff`), its section
picked by `BlendDecision::CapTransverse` (the cap normal's departure from
the ruling, in meters at the link's own extent, the lever the
shared-ruling hypothesis is metered at): Zero where the cap is
perpendicular to the ruling, definite where it is oblique. The band
ends in that plane's section of it, an exact stored arc about the
spine's crossing — of the circle of the band's radius, or of the
ellipse whose minor semi-axis that radius is and whose major is the
radius over the tilt's cosine, built through the ellipse door
(`Curve3::ellipse`). The departure is the one decision of circle
against ellipse: a definite one is the exact ellipse however
near-circular, its axes' difference `r·(sec θ − 1)` second order in
the tilt. An oblique cap whose three face normals are dependent — a
cap that nearly contains the ruling — refuses
`UnbuiltEnd::DependentNormals` under
`BlendDecision::CornerIndependence`, as a plane–plane end does. The carve
(`blend/open/ruled.rs`, beside the planar band's
`blend/open/planar.rs`, both cutting off through `blend/open/end_face.rs`;
the rim phases stay in `blend/surgery.rs`)
mints no strut: the cap's two
rim edges are split at the trimlines' feet, the arc is `mef`'d across
the cap, one trimline `mef` per support carves its strip along the
ruling, and the crease's `kef` with two `kef`/`kev` pairs folds the
slivers in and retires the old vertices — the trimlines described as
the band's tangent contact with a curved support, the arcs as its
transverse intersection with the cap, on either material side. On
either side the cap loses the sliver between the arc and the old
vertex, cut away on the convex side and covered by the fill on the
concave side; a through-feature between the two caps, wholly inside
the material the band removes or fills (a bore on the convex side, a
bar between end walls on the concave side), goes with it, its cycles
leaving the caps and its faces the body (predicate 2, above; a blind
bore or a pin, whose far faces the ruled band has no exact core to read
in, refuses as a bound), and every other edge of the cap stays where it
was — the edges of its other cycles (a bore's ring, or the outer cycle
where the cut runs in a ring) and those of the cut cycle other than
the two rims it shortens (a notch in the outline). Each is metered
before any mutation, over its own window, against a region that
encloses the sliver: the disc about the spine's crossing out to the
farthest the sliver reaches, less the inside of the band's section
(the circle, or the ellipse), cut down to the half-plane towards the
old vertex that the sliver lies in and, on a round end, to the box the
sliver spans in the section's own axes — so a tilted section's long
major axis reaches no edge the sliver does not. A straight edge is
read point by point, at every scalar: it is clear when each of its
points is clear of one face of the region or another, the least over
the segment taken at its ends, the centre's foot and the faces'
pairwise crossings, all closed-form, with an ellipse's inside read
through the disc of its minor semi-axis. A crossing whose divisor's
enclosure meets zero is skipped rather than spread over the edge.
A circle or ellipse edge must clear one face whole.
The meter is
the same ring carry-through pass under the same
`BlendDecision::RingClearance`. The region contains the sliver, so it answers
only "clear": a cycle with an edge not definitely clear of it is read
against the sliver itself, bounded by the arc and the two rim pieces
(on the plane–plane chamfer's chord end, the triangle, above). A cycle with a sampled point certainly inside and
another certainly outside crosses, and refuses `RingClearance` as a
measurement, the inside point's depth (the cut cycle always has points
outside, its rims running on past the feet). A cycle other than the cut
one that misses the arc and has a point inside lies wholly inside, as
predicate 2's verdict reads it; anything else is a bound, `RingClearance` with `bounded: true`
(`crates/sweep/tests/band_ruled_cap_ring.rs`). A bore wholly inside the
D-rod's sliver, or a keyhole crease's, goes with it at
`ΔV = −2·A·L + π·a²·L`
(`band_ruled_cap_ring::a_bore_inside_the_d_rods_removed_sliver_goes_with_it_at_the_closed_form`,
`review_band_ruled_ring_probes::a_bore_in_a_keyhole_creases_removed_sliver_goes_with_it_at_the_closed_form`),
and its wall's name, carried by the fillet before a radius edit that
puts it inside, resolves `Vanished` on the face-clearance flip after
(`editor-core` `edit_ruled_carve`). A
curved end face refuses typed.
Consumer: the rod with a flat milled along it (`cylinder ∖ box`), both
creases in one call, at the prism closed form `ΔV = A_section · L`
(`crates/sweep/tests/fillet_h7_transverse_cap.rs`), and the same rod
cut off by a tilted plane, each crease removing its section over the
length at the section's centroid
(`an_oblique_cap_cuts_the_ruled_band_off_in_an_ellipse`). A body whose
band an ellipse trims, of either band, measures through the certified
quadrature, tessellates, and takes a boolean beside, through or wholly
apart from the band (`crates/sweep/tests/band_planar_oblique_fillet.rs`). The
CONCAVE ruled band — the material-adding side, the fill covering the region
under the arc — is pinned through the extrude door too: a rod's section
standing on a block's top edge (the sunk rod,
`crates/sweep/tests/review_fillet_h7_r1_probes.rs`, `ΔV = +2·A·L`). The
`CylinderCylinderCylinder` consumer is a pair of parallel rods meeting
along a common ruling, on either side, each through either door. The
waist (the extrude of the two circles' major arcs, or `rod ∪ rod`) has
concave creases, and its bands add the region under the waist between
the two rods' arcs and the ball, at `ΔV = +2·A·L`. The lens (the
extrude of the two minor arcs, or `rod ∩ rod`) has convex creases, and
its bands remove the lens's tips, at `ΔV = −2·A·L`
(`crates/sweep/tests/a_rod_pair_fillets_its_cylinder_cylinder_creases.rs`).

## Conventions every sweep keeps

Moved from DESIGN `[topology]` on 2026-10-17. Bracketed ids (`[topology]`, `[coincidence]` …) are `docs/DESIGN.md`'s clauses.

- **The minimal sphere at rest is V2/E1/F1**: one face, one meridian,
  two pole vertices. A full revolve sweeps every wall in one band, so a
  CURVED wall's meridian is its seam, a wrap edge, and where that wall
  reaches the axis its pole or apex is the edge's tip, of valence 1,
  the loop walking the edge out and back (`docs/DESIGN.md`
  [topology], the seam clause and tiers 2 and 3). A full revolve emits
  each PLANAR wall as one face with no meridian: a disc's centre is
  interior to the face, not a vertex, and no revolve returns two
  adjacent faces on one plane.
- **A sweep's carriers come from its frames** (`docs/DESIGN.md`
  [intent.stored], nothing flows back toward the description; [scalars],
  a frame is built from its own inputs). A cap is its station's frame:
  its normal is ± the frame's normal, signed by the profile's winding,
  its origin is the frame's origin moved by the sweep, and its
  reference direction is the frame's first axis. A wall, a rim and a
  strut each take the frame turning a direction the sketch holds
  (`crates/profile/README.md`, the profile format). No sweep fits a
  plane to vertices it placed, or divides the difference of two of them
  by its own length.
- **The extrude/full-revolve hole asymmetry is structural** (moved from DESIGN):
  extruded holes are cap-to-cap tunnels
  (one shell, genus); full-revolve holes, and the gaps between a full
  revolve's axis runs, are cavities (a shell each, through
  `topo::insert_void`); partial revolve is extrude-shaped and carries
  holes in its one shell. Sweeps emit single-shell primary boundaries.
