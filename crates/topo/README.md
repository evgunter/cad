# topo

This crate describes a solid by its boundary. A **B-rep** (boundary
representation) is faces on surfaces, edges on curves and vertices at
points. An edge is two **half-edges**, one for each face beside it,
running opposite ways. `Body<T>` holds these in typed arenas, and only
the Euler operators build one (`docs/DESIGN.md` [topology]). On top of
that the crate has the validation tiers, splitting by a plane, the
booleans, the reading of contact, shells and offsets, and the queries.

Which way things point is stated once, in `src/entity.rs`. Results
repeat ([determinism]): arenas are walked in slot order, no hash
container feeds a decision, and every walk is bounded.

## One home, by what the code is about `[topo.homes]`

**A module lives where its signature says, and never where its reader
is.** A reading that lives with the operation that first needed it gets
written again by the next one. The tests are asked in this order:

1. **It takes no `Body` and no arena key.** It reads a surface or a
   curve, or a pair of them. It belongs in `geom-brep` or `geom`. How a
   curve meets a face is one table there,
   `geom_brep::curve_face::route`.
2. **It takes a `Body`, and names no type that an operation's directory
   declares.** It reads a body, builds one, or operates on one. It is a
   module at the crate's root, or a method of `Body`, named for what it
   reads.
3. **It names a type of an operation.** It belongs to that operation
   (`boolean/`, `splitting/`).

From this, an operation's directory is a leaf. What it offers is `pub`
and re-exported by `lib.rs`, and nothing in it is `pub(crate)`. Nothing
outside imports from it, tests included, and the two operations do not
import each other. A shared reading refuses with an error type of its
own. A predicate's name starts with the module that decides the margin,
and not with a caller's.

The compiler holds the insides: they are `pub(in crate::<operation>)`,
so naming one from outside does not build.
When you need one there, it belongs at the root or lower. An offer of
one operation used inside the other belongs at the root too, and
`scripts/gates/engine-doors-cross.sh` holds that. It reads each
operation's offers from `lib.rs`'s re-exports and keeps no list of its
own.

## Where in the code

Each module's header has its own rules and what it does not do yet.

| Area | Modules, in `src/` |
|---|---|
| Arenas, entities, provenance | `body.rs`, `entity.rs`, `geometry.rs`, `provenance.rs`, `live.rs`, `unresolved.rs` (a key that names nothing) |
| Euler operators | `euler.rs`, `euler_kill.rs`, `euler_ring.rs`, `strut.rs`, `split.rs`, `movefac.rs`, `revert.rs`, `attach.rs` |
| Validation | `validate.rs`, `edge_wedge.rs` (how two faces meet along an edge), `face_normal.rs`, `sector_face.rs`, `sector_shape.rs`, `loop_crossing.rs` (a planar face's boundary against itself) |
| Contact at rest | `census.rs`, `contact.rs` (the vocabulary) |
| Which cells of a result its door made | `made.rs` |
| Whether two faces are one surface or tangent | `carrier_pair.rs`, `contact_verify.rs`, `touch_at_rest.rs` (the line or circle that they touch along), reading `geom_brep::{carrier_eq,plane_eq}` |
| Whether two faces on one surface meet at all | `census/one_carrier.rs` |
| Whether two faces on one surface overlap | `chart_region.rs`, `chart.rs`, `chart_iso.rs`, `pcurves/{decision,lift}.rs` |
| Where a line lying on one or two faces' carriers runs inside them | `line_runs.rs` |
| Where an edge meets the line or circle that two surfaces are tangent along | `tangent_line.rs` |
| The extent that two faces' touch is read over | `faces_meet.rs` |
| What a touch of two edges says of their faces, at any point of its arc | `touch_arc.rs` |
| The room that a face or an edge can occupy | `cover.rs`, `boxes.rs`, `face_balls.rs`, `face_reach.rs` |
| A loop in its face's chart | `pcurves/lift.rs` (`Lift`), `joint.rs` (the one decision of a joint), `pcurves_rings.rs` (where a hole lies) |
| A point against a spline face's edges | `spline_trim.rs`, `chain_parity.rs` |
| A flat face against a region that flat sides bound | `flat_region.rs` |
| A cell of a chart against a face | `cell_region.rs`, `pcurves/tier3.rs` |
| Clearance between two sets of faces | `clearance.rs` |
| Splitting by a plane | `splitting/`, `chord_join.rs`, `ring_path.rs`, `null.rs` |
| The solid that some shells make | `carve.rs` |
| Booleans | `boolean/`: `mod.rs` and `reduce.rs` (find the events), `vtxfac.rs`, `sectors.rs`, `recl.rs`, `tables.rs` (classify), `insert.rs`, `join.rs`, `finish.rs`, `zip.rs`, `one_cycle.rs`, `slit.rs` (build), `glue.rs`, `records.rs`, `nary.rs`, `material.rs`, `combine.rs`, `voids.rs`, `ops.rs`; and `meeting.rs` (which pairs the join takes, and what to advise for the others) |
| Whether a point is in a face or a solid | `contain.rs`, `region.rs` and its arms `{sphere,spheroid,torus,ruled,spline}_region.rs`, `solid_contain.rs`, `rim_wedge.rs`, `surface_group.rs` |
| Placed parts | `instance.rs`, `transform.rs`, `separation.rs`, `separating.rs` |
| Shell, draft and offset surgery | `shell.rs`, `draft.rs` and `draft/added.rs`, what a draft adds against the other solids (`docs/DRAFT-DESIGN.md`), `replace_face.rs`, `offset_general.rs`, `offset_together.rs`, `offset_axial.rs`, `cuts.rs`, `moved_cells.rs`, `merge_faces.rs`; the rules are in `crates/geom-brep/README.md` (O1–O6) |
| Which way a face leans against a pull, whether a body releases along one, and whether faces have a least draft | `lean.rs` (`docs/SELECT-DESIGN.md` §1), `release.rs` and `least_draft.rs` (`docs/DRAFT-DESIGN.md` DR6) |
| Queries, read-back, mass properties | `query.rs` (`crates/verbs/README.md` S1), `readback.rs`, `props.rs`, `ray_walk.rs` |

**A door whose argument is about the material takes a finished body. An
offset door, whose argument is about a chart alone, takes a `Body` in
construction.** `shell` is of the first kind, since "inward" has no
meaning until validation has shown which side is solid, and so is
`draft_faces`, whose angle is of a wall's outward normal. The offset doors
under it move a surface along its stored normal, which no face's sense
decides. `shell` runs them on a clone. Their result is finished only by
`AtRestBody::validate`, which refuses one that the move turned inside
out (`NegativeVolume`, or `RingOutsideOuter`).

**A loop's position in a chart is read by one type, `Lift`.** On a
finished body it reads the stored rows, with no tolerance, and a missing
row is an error. In the middle of an operation it decides them, at the
caller's band, and stores nothing. The caller says which, and neither
falls back to the other.

## Contact census and glued contact (the CONTACT-DESIGN clauses, C1–C8)

`crates/geom-brep/README.md` has C-numbers of its own. Those are always
cited with their name (`CURVED-DESIGN C7`).

Two solids may touch. A touch is a coincidence, so it is decided once,
from values, and written down ([coincidence]). Four words carry this
section:

- the **census** finds every place where cells of a body coincide (tier
  3′, `validate_pseudomanifold`);
- a **glued pair** is two faces that an operation decided are one
  surface, or are tangent along a curve, with the class that makes them
  (C4);
- a **decision** (`Coincidence`) is a coincidence that an operation
  decided from values: which two cells, what relation, where, and by
  what margin;
- a **record** (`ContactRecords`) is a touch that a body carries. It
  cites the decision behind it: the operation's own (`Decided`), or an
  input's that it carries on (`Carried`). None can be made without one,
  and a record that cites a row its operation did not return is refused.

**In a boolean, zero glues and the band refuses** (D10). A margin
decided zero is a coincidence, and is recorded where the two faces meet,
for the document's lint. A point where an edge passes through a face is
not one: the crossing puts it there, and no margin decides it. No flag,
mode or setting changes what glues.

**At rest, records and touches must match.** A record with no touch is
`StaleContactDeclaration`. A touch between two solids that one operation
made, with no record, is `UnrecordedContact`. Two copies or two imported
parts had no operation to decide between them, so there the census
decides, and writes the record that its next run confirms. A split, a
shell, a blend and a draft decide between the solids of their result the
same way, but only of the cells they **made** (`made.rs`). A cell is
*carried* only where the door left both the cell and the material round
it as they were, and two carried cells do to each other what the
operand's did ([topology.tiers], "An op answers only for what it made").
So an edge of the operand that lies on a split's plane is made, though it
keeps its place. A pair that they cannot read is handed back beside the
body (`MadeRead::unread`) and refuses nothing.

A split and a shell only take material away, so an overlap that they
meet is the operand's, and they say nothing of it. A blend that fills
and a draft that leans a wall outward add material as well. What two
solids share now and did not share before is theirs to say, once for the
two solids: an overlap (`MadeRead::overlaps`), or a pair that they could
not decide (`MadeRead::undecided`). Either is handed back beside the
body and refuses nothing. A record that a blend carried
onto an edge or a vertex it made stands only where this reading finds a
touch there too, and not the materials meeting or a rest that holds it
(`census/made_touches.rs`).

Two copies can overlap in one place and rest on each other in another.
The census then says both: it records a touch where it reads the two
materials apart beside it, and leaves the overlap a finding.

Inside one solid, two cells that meet are the embedding question's to
refuse ([topology.tiers]). *Not yet*: until the gate asks it, the census
looks there for a few kinds only (`census.rs`, "Discovered within one
solid").

**C1 — How two boundaries can touch at a point.** Take a point inside a
face of each. Write each boundary as a height over its tangent plane,
with its material below.

| | Class | What it is |
|---|---|---|
| normals cross | *transverse crossing* | interference |
| normals agree | *aligned tangency* | the materials overlap nearby, so it is never a contact |
| normals oppose | *point touch* | the gap grows in every direction |
| | *curve touch* | the gap stays zero along one curve, and grows across it at the rate `κ_rel` |
| | *conformal* | the gap is zero over an area |
| | *crossing touch* | the gap has both signs: interference |
| | in the band | escalates |

Each boundary between classes is a decision at a stated order: the angle
at the first, the curvature at the second. Whether the two are one
surface is not read order by order: the carrier ladder decides it (C2).
Nothing is classed by being near. *Not yet*: whether the gap takes both
signs is not tested over all directions. A crossing touch that showed
only away from the direction sampled would be missed, though no case
built today is known to reach that
(`work/censusread/a-touch-is-not-tested-for-a-crossing-in-every-direction.md`).

**C2 — Contact over an area is contact on one surface.** Two analytic
surfaces that agree over an area, however small, are one surface. So the
carrier ladder decides contact over an area, over the extent used (the
*consumed extent*, `crates/geom-core/README.md`), and no sampling does.
This is the *identity lemma*. A spline is rational by pieces, so this
holds one knot span at a time, and a coincidence over part of a span
escalates. One surface may have two charts. C3 says how those are
matched.

*Two solids of one body* are to be read by the embedding question, round
the ties between them ([topology.tiers]). *Not yet*: the gate does not
ask it (`work/embedgate/the-at-rest-gate-certifies-embedding.md`).
Between two solids, the census asks of each pair of faces in reach:

- unless a touch it found already says that they meet, whether a
  direction or a depth separates them (`separating.rs`,
  `census::depth_gap`), or, where one is an elliptic wall, a gap all round
  its axis (`census::elliptic_gap`), or, for two planar faces, a reading
  in the plane of one of them (`census::in_plane`);
- and where they do meet, which side of the meeting each solid is on.
  The meeting has to read as rest.

Everything else is excluded: it refuses `CensusUndecidable`. This
*exclusion step* takes in **a curved face that meets any other face**,
so some valid shells of several solids are refused
(`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
**Whether two faces on one surface share material at a point** is read
from the order of their edges round it (`census.rs` `corners_meet`,
`ray_order.rs`). Two edges that leave the point nearly one way are ordered
by what they do as they run, and not by their directions alone. Where a
touch's arc holds the point, the touch says which side the one runs on
(C5, `crates/geom-brep/README.md`), and two edges of which one ends before
they are a band apart run together. Two corners share material where a
stretch between two edges that do not run together is in both. Every
order of the edges is tried, and one stands where all the pairs can be as
they are read, each direction up to thirty degrees off, which is as far
as a touch turns one. The answer is what every order that stands gives.

A touch inside a sphere's or a cylinder's face has a reading, but no
body reaches it, because the pair refuses first (same row). **A straight
edge in a planar face of the other solid is read, though a wall of it is a
cylinder or cone**: the wall is read as its chord (`src/link/README.md`).
So a rod that is sunk in a block by more than the band is found to overlap
it where its seam lies in the block's top, whatever the turn between the
two. *Not yet* where the top ends near the point read, across the seam or
along it (as a thin plate's does), or where a second wall of the edge does
not read (`work/censusread/a-ruled-edges-crossing-is-read-only-near-it-where-the-face-is-short.md`).
A rest there is the edge's alone, and the wall and the plane still
refuse as a pair, since they may meet again farther on. Elsewhere the
touch is refused as unread (`TouchUnread::Curved`). *Not yet*: such an
edge along or across an edge of the other solid
(`work/censusread/two-ruled-sheets-meeting-along-or-across-an-edge-read-no-side.md`).

**An unread curved touch does not hide an overlap.** Two solids that cross
at one site overlap whatever another site is, and a touch that no reading
here reaches says nothing against the body. So it waits for a decided
crossing at another site of the pair, and refuses where there is none. A
fault (a corrupt body, or two readings of one fact that disagree) ends the
pair's reading at once.

**A record licenses a coincidence, and never a side.** It says that two
cells touch. It does not say that the materials keep apart, and it
excuses no meeting and no face from being read. So every meeting of two
solids is read for its sides, whether a sweep found it or a record named
it. At a point, it is read once for the pair of solids, from every face
that each has there. Where an edge of each crosses the other, the two edges
answer if they rest, and every cell of both solids answers otherwise.
Such a rest leans on the census finding every other two cells there as a
touch of their own, which it searches for and does not prove. *Not yet*:
such a point with a curved wall there beside the two edges, which keeps
the crossing that the edges read, and an edge that touches a round face
that is hollow, or beside another curved wall
(`work/censusread/a-round-wall-over-a-ridge-leaves-a-sound-pair-a-crossing.md`),
and a touch whose curved face or edge no reading reaches is held on its
record, or on the confirmed pair that answers for it
(`work/atrest/declared-only-meetings-clear-at-the-census-gate-unread.md`).

The census reads all of these. The gate reads them but for a point that
two solids share. At a vertex, or where two edges cross, it confirms the
point, and where the solids lie is asked of the whole pieces (*Two solids
are each outside the other*, below). *Not yet*: where an edge of one
touches a face of the other inside both, it confirms the point, and
nothing asks where the solids lie
(`work/censusread/the-gate-reads-no-side-where-an-edge-touches-another-solids-face.md`).

A refusal advises moving the geometry until the faces clearly touch or
clearly part (`CONTACT_RECOURSE`). It does not mention a tolerance,
since none would help.

**C3 — A record is a pair of cells, and cites its decision.** What kind
of touch it is follows from the two cells.

- **A curve touch** is certified along its curve as a tangency is
  (CURVED-DESIGN C7). The curve is the edge's own where an edge lies in
  a face, and otherwise comes from the two surfaces, by the closed form
  that the operation used. A record of the touch at each end bounds it,
  unless it closes. An end with none is `UnrecordedContact`. *Not yet*:
  the gate does not ask it of two faces that touch along a line
  (`work/censusread/a-two-carrier-curve-touch-has-no-bounded-locus.md`).

  A straight edge in a plane, a cylinder or a cone is read in closed
  form: the whole edge is on the surface, and a piece of it is inside
  the face. Against a plane the edge may leave the surface past the
  face, so long as it is on it at both ends of that piece. One that
  leaves it over the face touches the face at a point, however slight
  the angle, and is no curve touch. The edge has no normal of its own
  to face the other way, so its side is its material wedge, which must
  lie clear of the face's material. *Not yet*: a curved edge that lies
  in a face has no reading, nor has the side of an edge whose own face
  is tangent to the other face where one of the two is a cone
  (`work/heldrecords/a-curved-edge-lying-in-a-face-is-recorded-by-its-ends-alone.md`,
  `work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`).
- **A point touch** is two cells whose insides meet at separate points
  without crossing. The point is found in closed form, or for two edges
  by bisection. It is certified to be strictly inside both. Where a face
  is one of the two, `κ_rel` must also be clearly positive. Whether the
  *solids* cross there is read from the faces round it.
  - **A spline wall on a plane** has no closed form, and is read by a
    certificate (`crates/geom-brep/src/wall_touch.rs`): the wall comes
    near the plane once, bends away from it every way there, and stays
    near it over an arc whose length is enclosed. The bend is a sign the
    enclosure proves, so a slight bulge is read as one, and both faces
    must hold the whole arc.
  - **An edge that ends a line touch** has its point on that line. Where
    a face–face record says that a face the edge bounds touches the other
    face, or a carried record of an edge that the operation merged into
    one of the two does, and the two surfaces are tangent along a line,
    the point is where the edge meets the line. Against the surface it
    would be a double root, which lies in the band. With no such record
    beside it, it is read against the surface.
- **A patch** is two faces on one surface, facing opposite ways, whose
  areas definitely overlap. The overlap is exact where both outlines are
  straight lines in the chart, as on a cylinder cut square, or arcs of
  circles and ellipses on a plane. Any other outline refuses, typed. No
  overlap means that the record is stale, two faces that only touch along
  their boundaries included. The area is never sampled, because a sample
  can miss a hole.
- **A vertex record** cites the decision that two vertices are one.
  Where a chain of such decisions implies it, it cites every one on each
  shortest chain.

*Which chart an overlap is read in.* The first that serves, in this
order:

1. the one chart, where the two faces have one;
2. for two planes, the plane of either. Moving between two charts of one
   plane keeps every length and area;
3. for two cylinders, one chart, with the other's outline carried over
   by the exact map between them.

The last two are gated by how far the two descriptions disagree over the
pair's own extent. So what is claimed is *within ε everywhere*, and
never *exact*. Any other pair refuses `ChartDivergence`. A contact of
higher order than two has no kind of record, and refuses, because a
record is only as strong as what was certified.

**C4 — What an operation glues, and as what.** A `GlueClass` is one of
four.

| Class | Surfaces | Senses |
|---|---|---|
| `Rest` | one | opposed: two solids in contact |
| `Continuation` | one | aligned: one wall carried on |
| `Tangent` | two, touching along a certified curve | not claimed |
| `Junction` | two, both ending on one circle | aligned, and no touch is claimed |

**Two faces are glued only where they meet**, on one surface or on two
that touch. A pair shown apart is no contact, however near its surfaces.
*Not yet*: a pair that no reading answers is glued
(`work/boxfinish/two-tangent-faces-that-no-direction-parts-are-glued-though-the-touch-lies-on-neither.md`).

**A pair is decided once, where it is glued**, on both faces and every
face that would move with them (`[topo.one-record.boolean]`). Its class
is that record, and every later step reads it from there and measures
nothing. So an edge that bounds a face glued to F as one surface lies on
F's surface, at every later step. Where it lies in F is still read. So
what such an edge's tangent measures off F is an error of the tangent, and
not a side. The reader of faces about a shared line reads the edge in its
own face's plane, and refuses where the edge stands no clearer of the line
than that error. *Not yet* at a corner
(`work/sectarms/a-fitted-edges-tangent-is-ordered-against-other-faces-with-no-charge-for-its-error.md`). Two
faces that no glue decided are never read as one surface. A
corner that meets such a pair refuses on its own reading. No node of a
document can declare a contact, a mate included, so no glue lacks its
record.

**Each class has facts that must hold for certain, and readings that
rule it out.** If any of these is in the band, the pair escalates. A
record at rest is held to the same facts. A reading against it is
`ContactContradicted`, a fault of whoever wrote the record. A touch that
has no record contradicts nothing. If its sides are wrong the *body* is
at fault (`CuspEdgesMissing`, `MaterialOnBothSides`).

- *`Rest`*: one surface over the whole extent used, senses opposed, and
  an overlap that is definitely positive (C3).
- *`Tangent`*: the surfaces within ε along the curve, normals parallel,
  and `κ_rel` clear of zero. Two samples whose normals agree at one and
  oppose at the other have a crossing between them.
- *`Junction`*: both faces end on one circle, the material fills half a
  turn all round it, the two leave it on opposite sides, and, where they
  share a length of it, each operand's own edges there are convex. It
  needs no `κ_rel`, because beside the rim the two faces do not meet: each
  runs on where the other stops. So a straight tube may leave a bend
  smoothly although `κ_rel` is zero at two points of the rim. Two faces
  that share only points of the circle, as where a cut crosses a pipe's
  joint, are not side by side anywhere along it, so no edge's convexity
  bears on them. Two that share nothing of a circle whose surfaces run on
  smoothly are not in contact there. A rim where any of this is not shown
  is read as a tangency.

**A continuation is not a contact**, so no record states one. Two flush
walls at rest are a *flush pair*, which the assembly's check reports
(DESIGN [assertions]). A union merges the two faces, reading the
decision and measuring nothing again. Where the two copies overlap, the
first operand's copy is kept, as everywhere.

**A tangent glue says nothing of the materials.** The thin wedge between
two sheets may be void (a contact), or filled by both solids (an
overlap), or be where a wall goes on (a seam). That is read where it is
used, on the result (C7). Two solids that share such a wedge interfere.
One solid that overlaps itself along a line lacks an edge there, which
is the operation's fault.

**A seam is a joint of the result where two surfaces meet smoothly.**
Its material fills half a turn. It belongs to the result and not to the
operands, since one tangent pair can leave a seam under a union, a knife
edge under a cut, and nothing at all. Where what a `Junction` needs holds, the
pair is one. The seam keeps the rim's own description:
the row that both walls share, where it is a side of two spline walls'
charts; `TangentIntersection` where `κ_rel` is clear of zero along it; and
otherwise the pair of surfaces. A row's curve is known in advance, so no
second order is asked of it: its certificate holds each wall's side to the
edge, at the edge's own parameter, and reads the touch along the whole of it.
A side that runs along the edge at another speed refuses there. *Not yet*: a
smooth seam of a spline wall that is no such row refuses,
since the second order has no reading of a spline. That is one inside a
wall's chart, and one between a spline wall and a wall of another kind, as
where a cylinder stands under a loft that leans off its rim
(`work/sectarms/a-smooth-seam-between-spline-walls-has-no-second-order-reading.md`).

**An edge that only touches the other operand's surface is not an
event.** An edge may end on that surface and never cross it, and then
nothing is cut. But "it never crosses" needs proof for the whole edge.
The proof is that the *parent carrier*, the whole surface of a face
beside the edge, lies on one closed side of the other surface. This is
the *one-sided cover*:

- **Only a glue proves it**: a rest, a continuation, a tangency, or a
  junction. A value that reads "tangent" does not. It was decided in the
  band, and a graze within the band refuses.
- **The tangency has to hold a side everywhere**, and not only near the
  touch. That is read per pair of kinds (`tangency_certifies_side`). A
  torus against a cylinder or another torus does not count, since a
  straight tube leaving a bend may cross the bend's surface farther on.
  A tangency round a shared axis does count, whatever the kinds, since
  its pose proves the side.
- **The side comes from the parent carrier**, and never from a value.
- **A sector that no reading shows off the other face is on that side**, at a
  tangency whose cover is recorded: its face is too short there to leave the
  other's tangent plane by ε. A pair of sectors that both read so crosses
  nowhere. Where the two faces do not both run beside a bound, the cover gives
  it no side (`sectors::tangent_lump`).
- **At a junction whose kinds prove no side**, the end's root belongs to
  the junction, and no cover is claimed. The edge has to leave on its
  own side of the rim, over a window that holds no other root
  (`geom_brep::curve_face::end_root`). Where that cannot be shown it
  refuses `JunctionEndUnread`, and says why.
- **At a junction whose two surfaces turn about one axis**, each lies on
  one side of the other, and the circle is all they share. Such a surface is
  a line or a circle turned about the axis, and a line and a circle that
  touch, or two circles, touch once. How far the faces run does not matter:
  not whether one comes back round a torus, nor whether it ends on the whole
  circle. The pose is asked once, where the pair is glued
  (`meet_at_the_rim_alone`), and a junction whose pose does not show it
  is read as one whose kinds prove no side. It holds of a sphere with a
  cylinder or a cone, of a ring torus with a plane, a cylinder, a sphere or
  another ring torus, and of some ring tori with a cone.
  - A cone's surface is both its nappes. A plane through the axis cuts it in
    two lines, one the mirror image of the other. A sphere on the axis is its
    own mirror image, so both lines touch it at the one circle and nowhere
    else. A cone's other line may cross a torus's tube, so the pose of
    those two shows the circle to be all they share only where it decides
    that line clear of the tube.
  - Two surfaces the band reads as touching may cross beside the circle, by
    less than the band. Then they stand within the band of each other the
    whole way, and one circle says where they meet.
  - So where both surfaces are curved, an edge of one is read against the
    circle, and not against the other surface: near the circle the edge is
    within the band of that surface, so a reading against it decides nothing.
    The edge touches where it meets the circle, and there it is placed in the
    face. A plane face still reads an edge against its plane.
  - Both of the edge's faces are asked, and an end of the edge on either's
    circle is on the circle. An end off it touches nothing, however near the
    other surface it is: that nearness is how slowly the two surfaces part.
    Which side of the other surface the face is on is not asked.
- **How an edge leaves a junction's circle** is by the side its own surface
  is on, at any junction whose glue holds that side. An edge lies on both its
  faces, so either's junction says it: a flat side of a quarter ball leaves by
  the ball's. The edge's end at the vertex has to be on the circle, and the
  edge not run along it. Then nothing measures how far off it gets.
- **A touch inside the edge** is read as two curves that meet, the edge
  and the curve its parent was glued tangent along. That holds whether or
  not an end of the edge touches too.
  - Where neither end touches and no such meeting is read, it waits until
    each operand's edges have been cut by the other. If a vertex then
    stands at the touch, it is read there. If none does, it refuses.
  - Where an end touches, every meeting inside the edge is still a touch
    of its own, however near that end it is. The ends are the whole answer
    only once each stretch that comes within the band of the surface has
    an end on the surface, holds a meeting, or is off the face. Otherwise
    it refuses.
  - An end or a meeting accounts for its stretch only where the edge comes
    near the curve nowhere but where it meets it, or once if it never
    does. That holds of a straight edge. It holds of a circle or an ellipse
    against a straight line, and against a circle that runs round the
    cylinder, sphere or cone it lies on, and of a circle round a torus's
    tube against one about the torus's axis. In the circle's own plane, or
    for any other curve on a torus, it is not known to hold, and the edge
    refuses unless each stretch is off the face.
  - A straight edge against a cylinder or a sphere, with an end that
    touches, is read by its ends alone and not against that curve. It is
    in the band over one stretch, and the end's record stands for all of
    it.
- **A straight edge that lies in a face**, flat or curved, is recorded
  along its length: once each operand's edges have been cut by the
  other, each piece of it that the face holds is an edge–face record.
  *Not yet*: a curved edge that lies in a face is recorded at its ends
  only
  (`work/heldrecords/a-curved-edge-lying-in-a-face-is-recorded-by-its-ends-alone.md`).
- **An edge that lies in the surface** is on it, as an edge in a plane
  is, where each of its own faces is decided to be on another surface.
  If one is not, the question is whether the two faces are one surface,
  and that has its own door.
  *Not yet*: an edge lying in a spline, cone or spindle face is on it only by a glue
  (`work/topo/a-departure-reads-no-side-of-a-spline-cone-or-spindle-face.md`);
  and the condition on its own faces is relied on and not checked
  (`work/topo/an-edges-on-by-lying-assumes-its-own-faces-are-elsewhere.md`).

**A cut reads its tool as material.** `[topo.cut-material]` A tool may
be several solids that rest on each other or overlap. Then `t − (p ⊔ q)`
is computed as `t − (p ∪ q)`: those solids are united first. This is
sound because a cut removes material, and `⊔` and `∪` have the same
material. Cut out as they stand, two solids that overlap would leave one
cavity whose walls cross. Nothing of the tool's inner meetings can reach
the result. So:

- a touch is the tool's own decision, carried on and not decided again
  ([coincidence.booleans]). A planar face record between two solids is
  taken at its word, as a `Rest`. A false one refuses where the union
  reads the glued faces, and never builds. No record says how the walls
  beside a seat lie, which may be flush or tangent across it, so the union
  of its two solids alone reads that;
- an overlap is on no record, so it is read (`[topo.one-run]`). Only the
  solids that a seat or an overlap joins are united, and any other stands
  as it is. A record between two solids does not say that they overlap
  nowhere else;
- no two orders of the tool's solids give two answers. How every two
  solids of a group stand is read before any two are united, and each union
  is given those readings and decides none of its own. *Not yet:* a union
  can refuse in one order and build in another, and then so does the cut
  (`work/bypiece/a-cut-refuses-in-one-order-of-its-tools-pieces-and-builds-in-another.md`);
- a record of the tool is a record of its material. Where a union did not
  leave the cell that it names whole, the touch is read again between the
  united solids, and cites that record. A touch that is on no record of the
  tool refuses;
- a record that says less than a planar face record refuses
  `ToolSeatUnread`: one between curved faces, which may be an area or a
  line, or one between lower cells of two solids that do not overlap, where
  they have a seat or seats alone join their group. Any other two solids of a
  group are judged by their own union, which has every meeting of theirs in
  it. A solid that touches itself over an area is `TouchesItself`.
  `ToolFuseRefused` is a refusal of a union, or a pair that the target
  reaches and no reading decides;
- the result is told in the tool's own cells, and not in the union's
  (`boolean/material.rs`). An edge that the union made has no such cell,
  so the naming is told what each is: a piece of an edge of the tool, or a
  seam between two of its solids, with the tool's faces on either side
  (`BooleanNaming::operand_edge`). What the union took of the tool's faces
  is told beside what the cut did (`LostRegions::fused`), since either can
  divide a face of the tool. Where the union merged several faces of the tool
  into one, a region of the cut under it is read against each, and holds
  those that it meets (`Through::read_regions`). A reading in band is
  refused, and never answered with all of them. An edge that the union
  joined can be several of the tool's, or one of them and a seam, whatever
  key it kept. The naming reads each by where it lies
  (`crates/editor-core/src/names/README.md`, "Flush edges"). *Not yet*: a
  point that the union made is not told, and a cut that keeps one refuses
  its names
  (`work/borders/a-cut-that-keeps-a-point-its-tools-parts-make-is-not-named.md`).

**A point is asked of a body solid by solid.** `[topo.body-material]` A
body's material is the union of its solids' materials (`BodyMaterial`).
The point-in-solid door reads a side off the first boundary that a ray
leaves or enters, so the faces it is handed have to bound one embedded
region. The faces of two solids that overlap do not: a ray from inside
one can enter the other before it leaves the first. A solid that holds the
point answers past one that refuses it, and nothing else does.

**One run reads an operand whole, so its solids may not overlap where the
run reaches.** `[topo.one-run]` A cut acts on its target piece by piece,
and a meet on both its operands (`docs/DESIGN.md`,
[operations.operators]), so what two solids of one operand share is in the
result with each. One run holds it once. So:

- two solids that overlap inside a box of the other operand's refuse
  `SolidsOverlap`, before the run. The n-ary door refuses the same of a
  member. A cut's tool is its material, and is united instead;
- how two solids stand has one reader (`boolean/solid_pairs.rs`), and four
  answers: apart, touching and no more, overlapping, or not decided;
- a union may join `t` to either of two overlapping solids, or to neither,
  but may not make one solid of the two. Once it has run, each two solids
  of an operand that a solid of the result holds are asked whether they
  overlap, and refuse `SolidsOverlap` if they do. So are two of which one
  has no face left: the other operand holds that one whole, so whatever
  overlaps it was joined with it. Where `t` lies wholly inside both, it
  adds nothing to either and joins no two, so the assembly comes back as it
  was: `[topo.by-solid]` answers so. *Not yet* in one run, which refuses there
  (`work/bypiece/a-union-with-a-solid-inside-both-of-two-overlapping-pieces-refuses-in-one-run.md`).
  The gate's own refusal of two joined solids that rest on each other comes
  after;
- a pair not decided refuses as one that overlaps does, and says what
  stopped the reading. To take it for a touch could keep the shared
  material once.

`[topo.by-solid]` is the door that answers there.

**A Boolean of overlapping solids is a run for each.** `[topo.by-solid]`
`(p ⊔ q) − t` is `(p − t) ⊔ (q − t)` ([operations.operators]), and one run
cannot state it where `p` and `q` overlap (`[topo.one-run]`). Today's means
is `boolean_by_solid`:

- a solid that overlaps another of its operand, or that no reading at rest
  shows to hold nothing in common with another, is a run of its own. The
  others are read in one run. A solid run by itself is right either way, so
  a pair that is not decided needs no decision. A cut's tool is always read
  whole, as its material;
- each run is published with the solids that it read, and its naming is
  about the operands as the caller holds them;
- the result says which solids of each operand each of its solids comes
  from, in one form for one run or many (`SolidRuns::from`): a part of one
  for a cut's target and for each side of a meet, every one it joins for a
  union, and for a cut's tool those that left it a wall. The faces tell,
  and of a solid that no face tells of, one that lies inside another, a
  point of it does. Where neither decides it says which it may be, of those
  whose boxes are not apart from its own;
- a contact recorded between two solids of an operand that two runs read is
  carried onto what the runs left of it, by the one carry of records, and
  cites the operand's record ([coincidence.booleans]). One that lands
  nowhere went with the material that a run removed. A cut's tool has
  none: every run reads it whole, as one material, and its walls are that
  run's;
- what two runs' results do to each other where no one operand holds both
  cells is read once, by the gate that every door has for what it made
  ([topology.tiers]): a cell that a run made against any of another run's,
  and a cell of A against a cell of B, each kept as it was. A touch there is
  the operation's own record. An overlap is the operand's, and is not said
  again. A vertex or an edge on the bound of a rest is held by the rest's own
  record, so the gate puts it on none of its own. One run may, where a cut
  makes a corner there;
- a union joins two solids of its two operands where their own union is
  one solid, and leaves every other solid standing. One that would so
  fuse two overlapping solids of one operand refuses `SolidsOverlap`,
  as `[topo.one-run]` says of one run. A solid that lies inside each of
  several is of each, and joins none to another;
- each run is the pair Boolean whole, so it settles how the pieces that it
  joins meet, or refuses. No solid is joined of what two runs left.

*Not yet*: a document's Boolean reads an overlapping pair whole where it
is no assembly's
(`work/bypiece/a-split-sides-cut-takes-one-run-over-pieces-that-overlap.md`).

**C5 — The gap between two faces is a signed length.** It is the
distance from the outer face's surface to the point of the inner one
that would touch it first, along the outer face's outward normal. It is
defined for two parallel planes, two spheres, two cylinders with
parallel axes, and a plane with a sphere or a cylinder.

- **Between faces that oppose each other**, positive is clearance and
  negative is interference. It reads the same whichever is called the
  outer, where it can be read from both.
- **Between faces that look the same way** the sign says which stands
  out farther. Swapping them flips it, and it is neither clearance nor
  interference.
- **Zero is a touch.** Two faces on one frame then rest on each other
  over an area. With separate frames they touch at a point or along a
  line. So contact over an area comes from structure, and never from a
  gap that drifted to zero.
- For a pin in a bore, the gap has no single derivative where the two
  axes coincide. There the derivative is enclosed as the whole unit
  ball.
- **A vertex or an edge** has a gap too: how far it stands out of the
  other's material.

A document measures it as an offset of the inner from the outer: the bare
offset between two flat faces, and otherwise the `min` or the `max`
(ERROR-DESIGN E3). The author says which is the outer, and nothing infers
it. *Not yet:* all are `MeasurePrimitive::Gap { outer, inner }`
(`crates/editor-core/src/measure.rs`,
`work/lever/a-measure-is-read-where-its-faces-carriers-are-stored.md`).

**C6 — An interference is always reported.** Inside one body it is an
error (`InstanceInterference`, `SameSideInterference`,
`TouchInterference`). Between two copies at rest it is a finding, and
only a one-sided `offset` assertion at that place quiets it (ASSEMBLY A5).
There is no switch for turning the check off. No class states a press
fit. An `offset` with a negative bound quiets the overlap, but a way to
state the fit itself is still to come (`docs/LONGTERM-IDEAS.md` I3).

**C7 — What a boolean makes of a tangent pair.** Where first-order
readings tie, the second order decides (CURVED-DESIGN C7). What is built
follows from the material.

*The curve is cut into pieces.* On a piece `κ_rel` keeps one sign, and
each face either runs through or ends. A piece ends where the curve
does, where a face's boundary meets it, and where `κ_rel` is zero. There
another branch of the section crosses it, so that point is a node, and a
vertex of the result.

*Across a piece there are four sectors*: under both sheets, over both,
and the two thin wedges between them. The operation says which are
material, and that says what the result has there:

| Material in the result | What stands on the piece |
|---|---|
| on both sides, void wedges | a touch. Each solid keeps its cells, and the touch is recorded, at each end too. A cut returns its operand, an intersection is empty, and a union is two solids, or one that is pinched |
| only in the wedges | two knife edges at one place, one for each wedge |
| on one side of one sheet | nothing. That face runs through |
| where both faces end and bound it | one edge: a seam at half a turn, a knife edge at zero |

A touch at a point is the same reading with no edge to cut.

*What is not certified refuses.* A piece whose `κ_rel` is not clear of
zero escalates. The curve is certified for a plane and a cylinder, for
two parallel cylinders, and for a circle round a shared axis. *Not yet*:
a tangency along any other curve, one with a node on it, and a rim where
the two sheets overlap beside it (`RimOverlapArmUnbuilt`;
`work/tang/a-nested-rim-whose-bend-changes-sign-has-no-overlap-arm.md`).
Each refuses where it is met, and is never left to be read as a graze.

*Contact over an area* is discarded whole from both sides, and the two
solids are joined along its outline once. So a union's volume is the sum
of the two.

At rest, `validate_pseudomanifold` reads the same things without a
boolean.

**C8 — Each case not built refuses by its own name**, so that building
one retires one refusal. *Not yet*: seeing that a spline and an analytic
surface are one surface
(`work/censusread/a-spline-and-an-analytic-surface-are-not-seen-as-one-surface.md`).
Whether a joint can *move* is not asked here, since a record is about
geometry.


## The body, its operators and its tiers

DESIGN [topology] and [topology.tiers] have the rules. This section has
what they rest on and how they are met today.

- **A body is a plain value.** Its cells are in arenas and name each
  other by typed keys. An edge's other half is computed and never
  stored. A loop is `Empty` or a `Cycle`, so no half-edge has a field
  that may be missing.
- **What an unusual loop means is stated once**, in `live.rs`, and no
  reader decides it again. A loop that does not close is a broken link.
  A ring of one vertex is a point on its face's boundary, and bounds
  nothing. An outer loop of one vertex is a face with no outline yet,
  and every question about that face's region refuses.
- **Solids only.** A sheet would need an edge with one face, and sheets
  joined three to an edge an edge with more than two. A set of a solid's
  own faces is named as that, and needs neither (DESIGN `[topology]`).
- **Only the Euler operators build a body.** Each keeps the
  Euler–Poincaré count true, so a body is well-formed by construction.
  In debug builds this is checked: what an operator says it added, at
  every call, and the whole body once for each public door, as the door
  returns (Ev, PR 2305). If one operator breaks a body and a later one
  mends it before the door returns, this check misses it. The feature
  `topo/per-op-postcondition` checks at every operator, for finding such
  a pair.

**Topology conventions.** One rule gives them all, the **interior-left
rule**: **walk a loop with the face's outward normal toward you, and the
face is on your left.** So:

- outer loops run counterclockwise seen from outside, and holes
  clockwise;
- the two halves of an edge run opposite ways. `Edge::he_plus` is the
  edge's own direction, and its curve's parameter increases that way;
- `next(mate(he))` goes round a vertex's outgoing half-edges clockwise.

Mäntylä's book draws all of this mirrored. So nothing is copied from its
figures. It is derived from the rule, and pinned by tests
(`src/entity.rs`).

**Face orientation sense.** `Face::sense` says whether the outward
normal is the chart's normal or its opposite. The face needs a bit
because most charts cannot be turned over: no change of parameters makes
a cylinder's normal point inward.

- **Reversing a body is exact.** `revert` flips the bit on a curved
  face, and on a plane negates the stored normal. Each normal is negated
  once, no number is rounded, and doing it twice gives back the same
  bits.
- **The bit is decided where the chart is.** A face cut from another on
  the same chart takes its bit. A hole that becomes a face takes the
  opposite one: its loop ran clockwise about the old face's normal, and
  an outer loop runs counterclockwise about its own. On any other chart
  the caller states it. A stated bit that contradicts a derived one
  refuses, before anything changes.
- **Whoever asks which way is out reads the signed normal**, or says in
  place why it does not matter. STEP's `same_sense` is this bit.
- **Where two faces are compared in one chart, the bit says which way each
  outer loop runs** (`chart_region.rs`, `ScaledFace::build`), and the loop's
  area only checks it: one that shows the other way refuses. A whole wall of
  a cylinder is compared by its heights alone there, which no order enters,
  so a wrong bit on it is not seen.

**The operator set.** `[topology.operators]` There are five pairs, each
a maker and its undoer: `mvfs`/`kvfs`, `mev`/`kev`, `mef`/`kef`,
`kemr`/`mekr`, `kfmrh`/`mfkrh`. With them goes `ring_move`, which is not
an Euler operator. It moves a hole from face to face within a shell,
because `mef` does not sort the holes of the face that it divides.
Inside the crate one more step deletes topology: `delete_lone_ring`
(`strut.rs`), a ring that is a lone vertex, with its vertex. It is `mekr`
and the `kev` of its bridge taken as one, so that no bridge is drawn. It
proves everything before it writes, and leaves the body that the pair does.

- **An operator does all or nothing.** Everything that can fail is
  checked before anything changes, and a refusal uses no key.
- **It makes its cells in a documented order**, so a replay gives the
  same keys.
- **The special cases are in the types of its arguments**
  (`MevSite::{Fan, Lone}`), and not behind a check.
- **The half-edge given first marks the side that is new or changed**:
  `mef`'s becomes the new face, `kemr`'s the ring, `kef`'s face dies,
  and so does the vertex that `kev`'s points at.

**Validity tiers.** `[topology.tiers]` DESIGN says what each tier
promises. Here is how each is checked.

1. **Tier 1** (`validate`) checks every link both ways: each key
   resolves, each half-edge has its mate, each vertex's half-edges form
   one ring, each face is in one shell. It does not check the
   Euler–Poincaré count, since those checks imply it. For each connected
   part of a shell `v − e + f − r = 2(1 − g)`. The count holds for each
   *part*, and not for each shell, because an operator may leave a shell
   in two parts while it works.
2. **Tier 2** (`validate_closed`) adds: no empty loop, no loose edge end
   but a wrap edge's tip, and one part to a shell. Each is banned by
   itself, since a shell can be in two parts with neither of the others.
3. **Tier 3** (`validate_geometric`) reads the geometry. `validate.rs`
   numbers its checks. The rest of this list is what they rest on.

**How the wedge at an edge is read (tier 3).**

- **An edge is legal where its two faces part** past the band, somewhere
  within the run that both have, on the side where the material puts
  them ([topology.tiers]). The outward normals at the edge say which
  case it is.
  - *They agree*: the faces run on to opposite sides of the edge, so they
    part at any angle, curvature and width, and nothing more is asked than
    that they agree, along the whole edge. Where that is not read, the
    class decides as it does below.
  - *They oppose*: one face stands over the other, with a thin blade of
    material or a thin slit between. Its thickness is what is asked.
    Today's means: over the shorter face's run `R`, the greatest of
    `sin θ·s + ½κ·s²` for `0 ≤ s ≤ R` is past the band, with `κ`
    positive where the sheets bend apart, and nowhere there does one
    sheet pass the other by more than ε.
- **Whether the edge is a crease or a tangency is asked only by a reader
  that needs it**, such as a fillet. It is a crease where no move within
  the band could take the edge off either face, or turn their surfaces
  tangent beside it. Today's means is how far apart the surfaces get over
  the same run, bending toward each other at worst:
  `max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²)`. A crease is past the
  band by that length. An edge that is not, and has no certificate as a
  tangency (`crates/geom-brep/README.md`, C7), is undecided, and the
  reader refuses.
- Where the normals agree and the class is undecided, check 4 keeps for
  the edge that its faces run on and that its turn is not told
  (`EdgeClass::Open`). It is no tangency, and the embedding question
  concedes no zero rate beside it. *Not yet* where one station reads a
  corner and another a tangency, which refuses
  (`work/restfront/an-edge-whose-class-varies-along-it-refuses-though-its-faces-run-on.md`).
- *Not yet*: the class, and the thickness of a blade or a slit, are read
  at the farther face's run and by the angle alone
  (`work/restfront/check-4-levers-a-wedge-at-the-farther-faces-run-so-a-narrow-face-inside-the-band-reads-a-crease.md`,
  `work/restfront/check-4s-fold-reads-a-crease-where-a-face-curves-back-inside-the-band.md`).
- **A corner turns only where the faces lie flat**, at a vertex or inside
  an edge ([topology.conventions]). Each piece of an edge that is cut at a
  fold is by itself a sound crease up to its end, so the vertex is asked,
  however it came to be there: cut by hand, by a Boolean, or read from a
  file. A fold or a pinch refuses, and names the vertex and both edges
  (`TurnFolds`); one that is not told refuses as undecided
  (`TurnUndecidedAtRest`).
  - *The vertex* is one that two edges between the same two faces share
    with nothing else, the corner turned one way on the one and the other
    way on the other. It is asked where checks 1 to 6 found nothing. A face
    has one normal there, since no face chart holds a crease (check 1,
    `CreasedSurface`), so a corner that turns there closes there. At a
    cone's or a spindle's apex, or where a side of a spline chart is one
    point, a face has no normal: a corner may turn there with nothing
    folded, and the check says nothing. *Not yet* where a third edge ends at
    the vertex too: a fold that is cut there passes
    (`work/loftmatch/a-fold-cut-where-a-third-edge-ends-passes-tier-3.md`).
  - *An edge that check 4 could not class* along its whole length may hold
    the fold itself, in a stretch by its end that the class was not read
    through. It is asked for each turn inside it, and one that is decided a
    fold or a pinch refuses (`EdgeTurnFolds`), whatever another turn of the
    edge leaves undecided. *Not yet*: where none is decided the edge is left
    with no class, and nothing says that it is undecided
    (`work/loftmatch/an-edge-with-no-class-whose-turn-is-not-decided-passes-tier-3.md`).
    Beside a vertex an edge with no class has the turn that it is decided to
    have just past ε from there.
  - *An edge whose faces are read to run on* (`EdgeClass::Open`) holds no
    fold, and is not asked.
  - Today's means: the reading that the loft takes before it cuts
    (`geom_brep::WedgeWalk::changes`, `turn_beside`, `stands_at`), between
    two rows or a row and a plane, and at a vertex between two analytic
    faces too. *Not yet*: a spline face beside a curved analytic one, and a
    spline face with no certified image of the edge
    (`work/loftmatch/a-turned-vertex-beside-a-spline-face-with-no-row-is-not-read.md`).
- **A wedge of zero or of a whole turn is legal** where curvature parts
  the two sheets: a cusp, and the slit that it is seen from inside. It
  is legal only if `κ_rel` is clear of zero. It is stored as the row of
  both its faces' charts where it is one, and otherwise as the
  `TangentIntersection` that it is, wherever the tangent certificate can
  prove it. The two are legal together, as each is the other reversed.
  This admits no lamina, whose sheets part nowhere.
- **Where more than two sheets meet along a line, the material says what
  the edges are.** Each creased sector of material is one edge, a sector
  of exactly half a turn is a face going on, and the sectors are
  disjoint. So a doubled cusp is two edges at one place. A face that
  touches an edge from outside its wedge leaves one edge, and a contact.
  No face passes through an edge's material. *Not yet*: a Boolean whose
  join would pair the sheets otherwise, on a line or on a curve, refuses
  (`BooleanError::CoincidentWedges`,
  `work/cleavetail/a-difference-whose-partner-ends-inside-a-slit-overlaps-its-wedges.md`);
  and two curved edges pass whose meeting is not read, or whose sheets are
  not proved apart between the points read
  (`work/sectarms/the-result-gate-passes-two-curved-edges-whose-meeting-is-not-read.md`).
- **Such a line that ends inside a face** is a ring of that face with no
  area, which bounds nothing. Where it reaches the face's boundary it is
  a slit of that loop. Where it closes inside the face, it cuts the face
  in two.
- **A reader that has no answer for a wedge of zero refuses**: a fillet,
  an offset, a mesh size.

**What else tier 3 asks**, and why:

- **No joinable vertex, and no mergeable faces.** Either is an operation
  that stopped half way (`JoinableVertexAtRest`,
  `MergeableFacesAtRest`). One that cannot be decided refuses too. The
  cuts of a curved wall that winds stay (`[topo.seams]`), and so does a
  curved run that the merge records as skipped.
  Two faces on splines are asked what any two
  are: whether one record that one of them wears holds both
  ([coincidence.door]). *Today's means*: one does where the two control
  nets, on one basis up to reversing, swapping or rescaling the
  parameters, are decided to lie within ε of each other at every control
  point; none does where each face has a point decided to be past the
  band from the other's whole patch. The points asked are the vertices
  and edge midpoints of its boundary, and where those say nothing, points
  inside the face: a grid in each Bézier cell of its chart, one more a
  side than the degree, those that its trim holds. Any other pair is
  undecided, and refuses. *Not yet*: a point inside a face too narrow for
  the grid, or whose trim is not read (its loops wind a closed chart, or
  its rows are not stored), so such a face that shares its boundary with
  another surface is undecided; comparing nets that a knot must first be inserted
  in, or a degree raised, or whose weights differ by one common factor
  (`work/sectarms/two-faces-on-one-spline-surface-are-not-read-as-one.md`).
  A spline face beside one on an analytic surface is not read either
  (`work/censusread/a-spline-and-an-analytic-surface-are-not-seen-as-one-surface.md`).
- **A pole or an apex in a face is a vertex of it**, so that a reader in
  the chart meets a singular point only at a vertex. One function reads
  whether a vertex is there
  (`geom_brep::chart_singularity::vertex_at_singular_point`), and STEP
  import goes through it too.
- **A face is one region** (`one_region.rs`): its cycles do not meet, and
  no loop of a planar face crosses itself (`loop_crossing.rs`). Where a
  loop only touches itself, tier 3 hands the touch to the gate, which
  refuses it (`UnrecordedContact`) where no record of its two cells is
  handed over. Two parts that touch leave touching sections on a face
  that a boolean cuts across them. Where a record it carries names two
  cycles of one face that meet at a point, the boolean makes them one
  cycle that passes a vertex there twice (`boolean/one_cycle.rs`). Where a
  circle had only the vertex the op gave it, the touch's vertex replaces that
  one. A cycle that touches itself can leave the face in two regions that
  meet at a point: the face lies between the two passes on both sides there,
  and not the void. A boolean divides a planar face so left, as its last step
  (`boolean/cut_apart.rs`): it joins the two passes by one vertex, at a
  point that a record of the result states, and at no other. Where it is not
  read whether the face is cut apart, the result gate answers first, and a body
  that it passes is refused (`FaceCutApart`). So where touches
  close a round (three rods, each on the other two), each of them is a
  vertex, and the region that they close round is a face. *Not yet*: the gate
  admits such a face, where its touch is recorded
  (`work/borders/the-gate-admits-a-face-of-two-regions-that-meet-at-a-recorded-point.md`),
  and a curved face is not divided
  (`work/borders/a-curved-face-cut-apart-at-a-point-stays-one-face.md`).
  Any other touch of a cycle with itself is left as its record.
  A spline edge that turns back within the band's escalation
  of one place is undecided, as the band cannot tell it from a cusp. So
  is one with two knots nearer each other than its control points are
  held (an `Interval` net 1e-10 m wide, at the default ε), as which way it
  runs between the two is not read. And so may be one that crosses itself
  by a loop under a hundred ε in radius: the walk finds the crossing, but
  not at an angle that it can prove.
  *Not yet*, where a spline edge of the loop meets another, or itself,
  inside both at no angle: a kiss, a crossing where neither bends to a
  side, or either with a second meeting so near that the two hardly leave
  the band between; and, at the least ε, a crossing close beside a narrow
  crease. Tier 3 refuses the loop undecided
  (`work/restfront/a-kiss-of-two-smooth-splines-on-one-loop-is-undecided.md`).
  *Not yet*, off the plane: two cycles that meet where neither has a
  vertex, on a spline chart only on a face the region arm exempts
  (`one_region.rs` lists them;
  `work/restfront/check-9-meeting-arms-silent-off-a-plane-and-on-ellipse-spiric-nurbs-edges.md`),
  and a curved face's loop against itself
  (`work/restfront/a-curved-faces-loop-that-crosses-itself-passes-tier-3.md`).
  Two loops apart along a wall can touch in space where the wall comes back
  on itself, which this rule does not ask. *Not yet*: no gate asks the
  embedding question, which does
  (`work/embedgate/the-at-rest-gate-certifies-embedding.md`).
- **A solid's outside is outside it.** Each shell's role is read, outer
  or void, by a ray aimed at one of its faces, or by the sign of its
  volume where no ray reads. There must be one outer shell. This is read
  after each face's sense bit has been held against the side that its
  loops say, because a shell that disagrees with itself has no side to
  read. A lamina fails here, and not at tier 2: its *topology* is that
  of a ball made of two halves.

  A volume is a sum beside an enclosure (`MassProperties`). The faces
  that have a closed form sum at the scalar, with their tangent and their
  expression, and the faces that a quadrature measures sum as an
  enclosure. The enclosure is a bound (`crates/geom-core/README.md`,
  DL5.2), so it never becomes a value of the scalar, and the two meet
  only in a decision or in a report. The sign is one decision, over both
  ends of the enclosure at once.

**A finished body** (`AtRestBody`) is a body and its contact records,
together. So an operation has its operand's records by having the
operand. It carries them on, adds its own, and pays for the gate once,
on what it returns. `AtRestBody::bar` says which tier it passed. *Not
yet*, against that:

- a record of a kind that the census has no reading for is held on its
  citation alone, a false one included
  (`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`);
- a gate asks for the record of only the touches that tier 3 hands it
  (a split's, a shell's, a blend's and a draft's reads those of the cells
  they made between two solids as well), so any other touch that no record names is finished at
  tier 3
  (`work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`).
  It waits on the census, which cannot yet read shapes that the
  operations build
  (`work/reachhold/boolean-door-runs-the-census-over-its-result.md`,
  `work/heldrecords/the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime.md`).

4. **Tier 3′** (`validate_pseudomanifold`) is tier 3 and the census. It
   allows two cells to touch, and never to cross.

**The number the census reads** ([topology.census]) is between two
cells, and never between the infinite surfaces that they lie on.

- **It is read over the extent that its verdict is used over.** A touch
  is used only on its curve, so a tangency of two faces is read over the
  part that both can occupy. Its second order is read as far off the
  curve as both faces run, on the side where they run farther. Two faces
  that do not both run off the curve have no second order to read, and
  the first is enough. A coincidence makes two cells one, so it is read
  over both, whole.
- **A Zero-gap vertex pair on two point keys in a finished body is its
  producer's defect.** Vertices that an operation knows to be one point
  share one stored point, whether it cut one vertex into copies or
  decided that two are one.

**The carry: how an operation passes records on** ([topology.records]).
A record is an unordered pair of the body's cells, with no copy of what
it touched as. Its kind is read from the cells. For each cell, an
operation says what it made of it: *held whole* by some cells, *divided*
into pieces, or *removed*. One carry reads that, for every operation:

- **Held whole**: the record moves to the holders, unread, since each
  holds all of the old interior.
- **Divided, or held by a cell that an offset or a blend moved**: the
  census reads the record again on each pair of pieces, and it lands on
  every pair that meets.
- **Between two cells that the operation made**: a split has one plane,
  so where its cells meet is where the record says. A boolean cuts with
  many surfaces, so it decides each such meeting, and the landing cites
  that decision too. A blend's gate reads the cells that the blend made
  against the other solids, so between two solids the carry leaves the pair
  to it. Any other operation refuses.
- **A touch is recorded once.** Where a planar piece rests over an area of a
  planar face, their rest holds its bound too, so the record of the two faces
  is the record of what the operation made on that bound. A split says of two
  cells that its plane made, one on each piece, that they meet, and keeps that
  record too. Two faces that touch along a line or at a point alone hold no
  more than that, and a cell made beside such a touch has its own record.
- **What an operation made is new, and not where the touch was.** The carry
  asks a made cell only whether the touch went there. For an operation whose
  gate reads what it made, as a blend's does, a made cell that does not read
  is no lost touch where the record landed elsewhere: the gate records what it
  does to another solid, or says that it did not read it.
- **Landing on nothing**: the record is used up where the touch itself
  was removed, or where the two sides went to different bodies. An
  operation that removes part of a cell names that part and the body it cut
  it in, and the touch is read against it there. Where the touch is there and a
  piece that is left of the same cell does not read, that piece is a cell that
  the operation changed, so the operation decides its touches: a blend's gate
  reads it, and any other operation refuses. A cell that the operation did not
  change is never read afresh. It keeps its record, or the operation refuses.
  Otherwise the record is stale. A cell that was not accounted for refuses.
- **A cut copies a cell that lies on it once for each run of material
  that the cell bounds there**, and says so where it makes the copy.
- **A cell that replaces another without holding it**, as a blend
  replaces its edge, takes no record.

A straight contact is confirmed from the records at its two ends, since
two lines with two points in common are one line. A curved one is
confirmed as a curve. A missing record is never inferred. How a record
is confirmed depends on what touches: a curve by samples along it and
bounds between them, an area by an overlap that is definitely positive.
A void inside a solid touches nothing, so the census says nothing of it.

An edge with more than two faces, or one vertex shared by separate fans
of faces, is not representable. Two cells at one place are, and that is
how a touch is kept.

**Structural conventions.** DESIGN [topology.conventions] has the rules.

- **Every cavity comes through `insert_void`**, so that its orientation,
  its evidence that it is inside, and its part in the census are in one
  place. Four things make one: a subtraction; a shell; a full turn of a
  profile with holes, or with gaps along its axis; and a concave blend
  that seals a blind hole. A hole in an *extruded* profile is a tunnel
  and no cavity, and so is one in a partial turn.
- **A solid is one piece of material.** An island inside a cavity is a
  solid of its own. Pieces that only touch are separate solids, and a
  piece that touches itself is one.
- **No op makes one solid of two pieces that rest on each other over an
  area.** The two may be solids of one operand whose contact no record
  names, since the census records only what it could read. So where a
  solid of a result holds faces of two solids of one operand, the result
  gate asks each pair of them itself, flat or curved (`boolean/ops.rs`,
  `Held::joined`). A pair found to rest refuses `TouchesItself`, and one
  that no reading parts refuses `JoinedRestUnread`. That two faces lie on
  two surfaces is no answer by itself, since the two may stay within the
  band of each other over all of one face: it parts them only where a known
  point of each face is past the band from the other's surface
  (`census/off_surface.rs`). A spline face is parted from any other by the
  part of its wall that it covers (`census/spline_apart.rs`). A pair left
  unread, such as a wall merged from both pieces and a face that it
  borders, is asked again of the operand's own faces, and is parted where
  every two that it came from are (`Held::apart_at_rest`). Pieces that stay
  two solids are not asked about. *Not yet*: two pieces that overlap
  (`work/bypiece/a-cut-by-a-tool-whose-pieces-overlap-is-cut-as-it-stands.md`).
- **An op settles how the pieces it joins meet, or refuses.** Two solids
  of one operand that end in one solid are joined where the op can show
  that they meet nowhere, or where a tie says where they do: a record, or
  a point that both hold. Otherwise it refuses `JoinedTouchUnsettled` and
  names the two (`boolean/ops.rs`, `settles_the_pieces_it_joins`). Inside
  one solid the census reads no two curved faces against each other, so
  what it says of the result is no answer. Today the op asks, in turn,
  whether each two faces of theirs are parted in the result, then what
  the operand's own census leaves open between the two solids, and then,
  where that is no more than that it could not look, whether a union of
  the two alone reads them to meet nowhere. Two pieces within the band of
  each other refuse as well, since that cannot be told from a touch. The
  split joins no two solids of its operand, and the other operations keep
  each solid's shells in a solid of its own. *Not yet*: two curved faces
  that a tie says meet at one place may touch at another
  that the census could not read
  (`work/importgate/two-joined-faces-recorded-at-one-place-may-touch-unsaid-at-another.md`).
- **A verdict of zero that only places topology is derived. One that
  makes two pieces of the result touch is a coincidence**, and is
  recorded. It is reported unless it is structural.
- **A boolean refuses neighbouring coplanar faces** (`NonMaximalFaces`),
  since the edge between them is no edge of the shape.
  `merge_coplanar_faces` removes them, and merging is never silent. A
  boolean merges its own output as its last step, since the seam makes
  such pairs. A planar group that it cannot merge refuses, so that its
  output can always be an operand. A curved face with a hole keeps one
  edge as a bridge to it where the seam crossed the face more than once.
  *Not yet*: which piece stays is a fact of the document. It follows the
  order in which the join made the cells
  (`work/selftouch/which-of-two-seam-pieces-a-spheres-annulus-keeps-follows-how-the-sketch-was-started.md`)
- **Edges at rest are maximal.** A vertex is *joinable* where exactly
  two edges meet, between the same two faces, and are one curve: they
  lie on one curve of one pair of surfaces, or on one row of one chart,
  and that curve is regular there. The vertex then says which branch
  both are on, and nothing is compared. Where the pair does not fix the
  curve, the two carriers are compared. A boolean records the decision
  where it rested on reading a carrier, unless both edges are pieces of
  one input edge. A pole, an apex or a crossing is never joinable, and
  neither is a vertex where the way the two faces meet changes
  (DESIGN [topology.conventions]). *Not yet*: one that stands on a point
  with another vertex, unless a boolean's records tie the two, both are of
  one shell and all their edges are lines (`edge_join::tied`), or a record
  names it and it is its shell's only one there (`edge_join::free_vertices`).
  Joined, their edges would touch where no record says so
  (`work/borders/a-groove-along-a-slots-wall-leaves-two-more-vertices-when-the-slot-is-cut-first.md`),
  and two shells' are not paired yet
  (`work/borders/lumps-that-touch-along-a-line-keep-a-vertex-where-their-edges-run-on.md`).
- **A closed edge keeps one vertex, its *conventional vertex***,
  wherever it falls. That place is the kernel's choice, so it has no
  identity of its own: it is named for its edge, and a reference or a
  pick there means the edge.
- **Merging never fuses two vertices**, and the carry rests on that. It
  deletes a vertex only with a loose seam edge, or where it joins two
  edges. The records of the three cells that a join replaces go to the
  edge that it makes, or, where that edge's end owns the touch
  (`crates/geom-brep/README.md` C5), to the cells that hold it there. The
  carry decides which, for every operation that joins or merges
  (`contact_records.rs`, `landings`). A boolean fuses two vertices of
  its result after its merges, where they cut a face apart
  (`boolean/cut_apart.rs`), and drops the record that said they touch. *Not yet*: a touch on another edge
  that the joined one meets twice
  (`work/censusread/a-restated-touch-of-two-edges-that-meet-twice-stands-and-is-refused.md`).


### The embedding question

DESIGN [topology.tiers] says what is asked: does a solid's boundary meet
itself, or another solid, only where the body says so? The places where
it says so are its *ties*: shared edges and vertices, shared points and
records. The certificate is in `src/injective.rs`, and
`src/clearance.rs` walks the pairs of faces. This section is the
argument.

*Not yet*: the certificate is built, and no gate asks it
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`). A finish
does not carry its facts over
(`work/embedgate/a-finish-carries-the-embedding-facts-of-unchanged-face-pairs.md`).
Nor is a solid placed outside another (C2).

**Everything is decided at the one band, and nothing that tier 3 decided
is decided again.** An edge's class, a tied vertex, a pole, an edge that
lies on both its faces' surfaces: the question reads them from the
verdict.

**Faces that share nothing** are more than K·ε apart.

**Faces that share something** are within the band of each other beside
it, at any angle. So their distance there says nothing. Three distances
still do:

- **Each part that does not reach what they share** is more than the
  band from the other face.
- **An edge that leaves what they share** has a *head* and a *rest*. The
  head is within the band plus ε of the other face all along, and the
  rest is more than the band from it. Nothing asks where one becomes the
  other, because the distance there is the band itself, which cannot be
  decided. A head has no greatest length, and how low it runs is not
  asked: the pair's proof shows that the edge does not meet the face
  there, and the rest shows that it gets clear. An edge that is all head
  refuses. A head has to end with room for its rest to be shown clear, so
  today an edge whose farthest point stands between 10 ε, the band's top,
  and about 10.97 ε is all head. It ends at the first place that leaves
  that room, so an edge that rises to just under 11 ε and dips again before
  it leaves for good refuses too, at its rest. If the census reads an edge
  that is all head as lying in the other face, it is a contact, and needs a
  record. *Not yet at the box scalars* (`Interval`,
  `Sym` over it): the rest is not asked there
  (`work/embed/the-rest-ask-at-box-scalars-needs-the-edge-read-correlated-with-the-other-faces-carrier.md`).
  *Not yet*: the question is handed no records, so an edge that is all head
  refuses whatever the census reads
  (`work/embed/an-edge-lying-along-a-face-it-meets-refuses-though-the-census-reads-it-in-the-face.md`).
- **Neither face is wholly within the band of the other.** One point
  clear of it shows that.

Each is a distance to the other face *as trimmed*, and never to its
surface run on. It is refined until it answers.

**A pair of small cells is certified, shown to cross, or split.**

- *Certified*: they meet only on what they share. No length gates the
  proof, and no rate in it is multiplied by a length. It
  stands on signs, read off their enclosures, and on distances within ε
  beside the shared part, and on distances past the band that stand a
  piece clear of a separator.
- *Shown to cross*: one cell has a point clear of the other surface on
  each side, joined by a path inside its face, and that path can only
  meet the surface inside the other face and off what the two share.
- *Split*, where a smaller cell could show either. Where none could, it
  refuses at once, and names the reading that it lacks. More budget
  would not help. The budget stops the rest: a touch from one side away
  from both boundaries, and a crossing no deeper than the band.

**One question may read so many pairs of cells, and only so fine.** The
pairs are its cap ([failure]), and the only bound on its work. A bound on
how fine it reads stands beside that: a cell is not split below a share of
its own face, today 2⁻⁴⁰ of its area.
On a large face that is still far wider than a short edge at a corner,
and a corner is read by its angle only in a cell that holds the corner
and little else. So a cell still wider than a small multiple of ε, today
16, is split on, and the question counts those splits: today 2,048. A
question that runs out of them refuses as it does at the share, by the
same name. One pair of cells left open refuses the question, so to find
that pair soon the splits go to one pair at a time: after the first few of
each two faces, today 256, a pair is taken as fine as it goes before the next
is begun. Those first few go to every pair alike, a level at a time, since a
crossing is an answer too and may lie in another pair. The order never costs a
certificate, which needs every pair read. A caller that sets a larger
share is answered at its own. What this gives up: a corner beside an edge
shorter than about that width refuses on a large face, as does one that
needs more splits. A crossing found only after the first few, or two places
shown to coincide, may be told as a refusal, and then which of the two is told
may turn on the order of the faces.

**A cell beside what is shared is read as one that holds it.** The proof
starts from what the two faces share, so a cell that does not reach it can
only be told apart by distance. Close beside a small angle that distance is
within the band, however small the cell. So both cells are grown until they
hold an edge the faces share, or where they share none, a vertex, and read
again: a proof about the larger pieces is one about the cells in them.
Whatever growing takes in is read too. *Not yet*: a straight edge on a curved
face is not grown to, nor is a vertex of one, nor one of two faces that share
an edge elsewhere
(`work/embedgate/a-cell-beside-a-shared-vertex-is-grown-to-it-between-two-planes-that-share-no-edge-alone.md`).

**A place that has two names is one place.** A spline chart that closes
holds its seam at both ends of its knot domain, so a face asked against itself
there would meet itself at no distance. The question reads such a face in one
lap of the chart's cover, on the net its volume is read on, and a face on one
side of the seam over the part of the domain that stops short of the other side.
A clearance between two faces has no such need, and keeps the whole domain.
Two places of one face that the wall itself joins within ε, round the seam or
not, are one place too, and no crossing. Taking them for one proves nothing:
their cells stay to be certified, or refuse. *Not yet*, and refused, by name or
at the floor:

- a face that winds the chart with no edge along its seam
  (`work/embedwalk/a-seamless-face-round-a-closed-spline-wall-is-refused-by-the-embedding-question.md`);
- one wrapped once round and cut off the seam
  (`work/embedsmooth/a-face-wrapped-once-round-a-closed-spline-wall-is-refused-at-its-own-cut.md`);
- one whose loops span more than a lap though no line across it does, as
  between two slanted cuts;
- one that touches both ends of its lap at a point or along part of an edge,
  which is split to the floor first
  (`work/embedwalk/a-face-that-touches-both-ends-of-its-lap-is-split-to-the-floor-and-refused.md`);
- one across the seam of a net that does not repeat: weights that are not
  equal, on knots that round when moved a lap;
- one beside a seam that is one point;
- one across a corner its wall turns at the seam, past about a right angle,
  which is split to the floor first
  (`work/embedwalk/a-trimmed-spline-face-across-a-sharp-corner-of-its-wall-reads-crosses-at-two-neighbouring-points.md`,
  `work/embedwalk/a-spline-face-across-a-sharp-corner-of-its-wall-is-split-to-the-floor-before-it-refuses.md`).

**A side is read at the order of contact.** The proof parts two pieces
by a *separator*: a surface, a plane, or a curve run on past its end.
Leaving what is shared, a piece moves off the separator at first order
if it leaves at an angle, and at second if it is tangent. The order is
counted along the piece, so a chart that collapses a side does not raise
it.

- Its offset is a leading term and a rest. The leading term is a
  coefficient of one sign, times a factor for each order, each zero only
  on what is shared.
- The rest is what the lower orders leave, which are zero only as well
  as the stored data is. The most by which it can win is one distance,
  and is conceded within ε. At second order that is the **depth**: (the
  first derivative left over)² ÷ (2 × the least second derivative). Only
  a first derivative that runs against the second can win. Between two
  spline faces it is read so, and elsewhere by its size, which is no
  less.
- The error of the shared vertex or edge itself is held within ε
  separately. Of an edge read over a family against a plane, that error is one
  sum: how far the edge is held from the plane, and the other face's image from
  the edge.
  It is one error for the pair. Each face holds its own image of the
  vertex or edge, off the separator either way, and what lets the two
  overlap is how far the one's image lies past the other's, read the way
  that is least. That spread is what is held within ε. Where the reading
  concedes a depth at the same points, the code adds the two and holds
  the sum, which only refuses more. *Not yet*: at a vertex the pair
  shares alone the spread is read across one plane between the two
  corners, and not the way that is least
  (`work/embedgate/two-planes-at-a-vertex-alone-are-held-by-which-one-slipped-further.md`);
  where an image has no value read off the separator, as under the graph
  of a curved edge, each face still concedes ε for itself
  (`work/embedgate/a-shared-cells-error-with-no-value-read-is-conceded-once-for-each-face.md`);
  and three readings hold the depth and the error beside it to ε each
  (`work/embedgate/three-readings-concede-a-depth-beside-the-gap-they-allow.md`).
- A shared edge that has no closed form on a face's chart is read along
  by no value. Whether that face's image of it lies on the other face's
  surface is tier 3's fact, one distance within ε. Where that surface is the
  separator, how far the corner's next edge starts from the shared one's end
  is added to it, and the sum is within ε. *Not yet*: an edge that tier 3
  passed with no bound on its distance, as almost every edge on a cone,
  keeps no such fact
  (`work/embedgate/an-edge-read-by-a-closed-form-hands-on-no-distance-so-its-shared-row-keeps-no-fact.md`).
- A face that passes a vertex more than once is read one corner each
  time, off the order of its own loops. The two faces meet in one of
  those corners at a time, so what is conceded is still one corner's.
  *Not yet*: a corner with a curved edge that is straight or past it
  (`work/embedgate/a-reflex-visit-with-a-curve-is-read-at-no-depth.md`);
  four coordinate lines at a vertex on a cylinder
  (`work/embedcorner/a-chart-face-pinched-at-a-vertex-by-four-coordinate-line-edges-is-untraced.md`);
  and a vertex where one of the curved edges is shared
  (`work/embedgate/a-point-a-face-passes-twice-with-one-pass-along-the-shared-edge-is-read-at-no-depth.md`).
- Orders one and two are read. *Not yet*: a contact of order three
  (`work/embedcorner/a-face-tangent-to-anothers-edge-at-a-vertex-is-no-tied-pair.md`).

**Whose tangency is it?**

- **The body's**: the two cells leave along a common direction, so every
  separator is tangent there. This happens at a cusp edge, where two
  edges leave a vertex along one ray, where an edge leaves inside a
  face's corner, and where two faces' corners overlap in one plane. Tier
  3 decided that they part. The question reads how deep they could still
  cross. If tier 3 has no such fact, it refuses.
- **The proof's**: a cell happens to be tangent to a separator that the
  proof chose, as where two edges of a face meet in a straight line. The
  body is fine either way. So the proof reads the cell another way, in
  pieces, or as one curve through the vertex, and a failure is never
  reported as a tangent contact.

**Two solids are each outside the other.** The question goes shell by
shell.

- **Where a shell shares a curve or an area with the other solid**,
  every piece of it ends there, so tier 3′'s reading of the sides places
  them all. The area's opposite senses say nothing about what leaves its
  rim.
- **Where it shares only points, or nothing**, it is one piece, since a
  point does not divide a surface. One point of it, clear of the other
  solid, places it.

The verdict has an entry for each shell, so a side that nobody read
refuses. Cells that a door carried unchanged owe none. Inside one solid
there is no outside to be placed in, so the sides are read at every tie.

**A finish asks only of what changed.** The certificate is a fact of two
faces and what they share. A pair that is bit for bit an operand's keeps
its fact, and costs nothing.

### At-rest census identity (CENSUS-REST-CLOSURE)

**A vertex on an edge, at rest.** A boolean splits the edge there, so it
never has such a pair. At rest nothing splits. So the touch needs a
backing: its own record, or a confirmed pair of faces, one with that
vertex and the other with that edge, whose overlap reaches the touch.
With neither it is `UnrecordedContact`. Both are written before the
census runs. The geometry agreeing with itself is no backing.

**Two copies of one part** have descriptions whose bits differ. So their
faces have no one chart, and a planar pair is read in the plane of
either (C3), certified within ε over its own extent. A cylinder pair has
the like. *Not yet*: sphere, cone and torus pairs, which refuse
`ChartDivergence`
(`work/nearcopy/a-sphere-cone-or-torus-pair-under-two-keys-has-no-chart-authority-every-scalar-asks.md`).

**Between two copies**, a touch that no record backs is no error. The
census records it, and the `unproven-coincidence` check reports it. A
pierce, or faces overlapping the same way round, is an interference
(C6).

### Crossing backability (MATE-4B-CROSSING)

A *crossing* is two edges in one plane that cross at a point
(`EdgeEdgeCross`). It is what an overhanging seat looks like: the top of
one block and the foot of another, neither inside the other.

**A pair of faces answers for its verified interface and for nothing
else.** That is the area where they overlap, with their materials on
opposite sides. So it backs a crossing (`census::ee_cross_backed`) where
the point is in the closure of that area, both edges lie in both planes,
and the sides are opposite. The edges need not bound the faces. Any
weaker rule would bless two solids that pass through each other.

**The side has three answers.** `OppositeSides` backs it. `SameSide`
refuses and says so, since it is evidence of interference. `Undecided`
escalates. A yes or no would lose the difference.

**Who reads sides at a touch:**

- **Along a line**, one reading of the two wedges, for two edges at one
  place or an edge in a face. A face of a cylinder, round or elliptic, or
  of a cone, beside its own ruling is read as its chord, no farther out
  than its verdict allows, because at the edge's length the arc may have
  bent back.
  Two directions part by the angle between them times how far both run, so
  a flat face beside a straight edge is weighed as far as it runs from the
  edge, however long the edge is (`census::sheet_reach`): two tall blocks
  whose narrow sides lean within ε as far as they run rest. Whether one goes
  into the other is a claim ([verdicts.bound]): a gap between them that is in
  band is a rest, since neither touching nor clear is an overlap, and a lean
  into the other that is in band is undecided. On a flat side each direction
  is held to the half of the side that it runs beside, since the two halves may
  run very different lengths.
  *Not yet*: a face is weighed at its farthest point from the edge's line,
  also where that is beside another part of the line than the two share, so
  an L-shaped face can be read as crossing where it is in band
  (`work/honeone/a-line-wedge-weighs-a-face-beyond-the-part-beside-the-span.md`);
  and a curved face, and both faces of a curved edge, are weighed at the
  edge's length
  (`work/honeone/a-line-wedge-weighs-a-curved-sheet-at-the-edges-length.md`).
- **At a point inside two faces**, on which side of each the other lies
  (`point::Sides`): each clear of the other's material is a rest, and one
  clear and the other not is a crossing. Neither clear is the crescent
  between them, which two solids would share and one solid may hold. A
  third face between the two at the point parts them, and its own two
  pairs are read instead. A spline wall's touch on a plane is always a rest:
  its certificate reads the wall over the plane's outward side and the
  wall's outward side facing the plane, and a wall that lies any other way
  has no certificate and no lane. *Not yet*: a third face that has the point on its
  boundary
  (`work/censusread/a-point-read-from-some-of-its-faces-can-be-called-a-crossing.md`).
- **At any other point between two solids**, the touch analysis
  (`rest::judge`).
- **At any other point where one solid touches itself**, all its faces
  there together (`rest::one_material`), at a vertex or where two of its
  edges cross or one touches a face. Where it cannot decide, it refuses,
  and never passes the point (`BoundaryCrossesItselfUndecided`;
  `TouchUnread` has the causes). *Not yet*, at the gate: a recorded point
  with a curved face or edge that no reading reaches is held on its
  record, and the body's bar is tier 3
  (`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`).

Every other use of a normal in the census does not depend on the sense.
`src/link/README.md` has the arguments for these readings: the tangent
cone, the first order and the second, cusps, lenses and lunes, a cone's
apex, and the chord.

**Confirmed pairs.** A pair of faces is confirmed where the census
confirms their record, or where they are planar faces of two solids that
it finds meeting over an area. It is decided once. A touch between a
cell beside one and a cell beside the other belongs to the pair where it
is in the closure of their overlap, and is decided by itself anywhere
else. The pair answers for the record of a touch that it holds, in the
band too, and not for its sides. Those are read once for the pair where
every face beside its two, at the touch, is behind them: each solid is
then on its own side of one plane (`Declared::parted_by_a_seat`). Where
one is not, as where a web goes on through the plane that its flange
rests on, they are read as any touch's are. *Not yet*: the sides of a
touch whose own meeting is read in the band
(`work/censusread/a-touch-in-band-beside-a-confirmed-pair-is-read-for-no-side.md`).
A record whose pair is not confirmed answers for nothing.

**Two walls with a seat between them.** Where two solids rest on each
other, a wall of each may meet the other's along their rims, and no gap
parts two faces that touch. The two have nothing to say of their own
where each is shown to keep to its side of the seat's plane and to climb
from it steeply. What they share is then at an edge or a vertex of each,
and the sweeps ask for that one by one (`census::seat_between` has the
argument). A wall that goes past the plane is not cleared, and neither is
one that leaves it level, as a round tangent to the seat's face does: an
edge can touch the inside of such a round, and no sweep asks for that.
*Not yet*: a gap in the sliver band between an edge of one and the inside
of a round wall of the other, whose rim is farther from that edge than
the band, is not reported, as [topology.census] asks
(`work/atrest/a-gap-in-the-band-beside-a-round-wall-over-a-seat-is-not-said.md`).

**Pairs that cannot be read.** Two planes in the band of each other are
one finding, `CensusUndecidable`, and not one for each of their edges
and corners. It says whether the pair may hide an overlap. `ThinInBand`
hides none thicker than the band, and blocks nothing else. `MayOverlap`
blocks the other touches of those two solids. A pair whose area could
not be read is `MayOverlap` too, unless another reading shows that it is
not. A definite finding always stands.

**A face beside a spline wall's touch.** Where a slab ends beside a touch,
or has a pocket there, the wall and the slab's other faces run up to one
plane, and no direction parts them. The touch's certificate does: outside
the near part the whole wall is over the plane by a proved height, so a
face on the plane or behind it, and clear of the near part, is clear of
the wall (`point::clear_beside_touch`). The record only names which plane
to read. A face that comes into the near part, or stands out of the
plane, is left as it was.

**An arc in a flat face's outline is read as a segment is.** Two flat
faces whose outlines hold arcs of circles or ellipses share an area, or
none, by the same reading as two polygons. A pair of flat faces that no
direction parts is refused only where an arc of one could meet the inside
of the other, since the sweeps read everything else that the two could
share (`census/in_plane.rs`). Two flat walls with a seat between them may
be cleared by either reading, and the seat's is asked first. *Not yet*: a
touch that runs over the end of such an arc is left undecided
(`work/atrest/a-touch-that-runs-to-where-an-arc-starts-is-undecided.md`).

**A pierce is never backed** (`EdgeFacePierce`). An edge that goes
through a face is interpenetration, and no record makes it right.

**An overlap needs a point inside both.** Two faces with a common
stretch of boundary cannot be walked to an area. So their outlines are
read whole first (`geom_brep::outline_apart`): decided apart, they have no
such point, and a pair of edges that cannot be placed leaves the pair of
faces undecided. Where they are not apart, one point strictly
inside both proves the overlap (`interior_witness`). Where to look is a
hint, and each point is certified, so the choice of hints changes only
what declines. Declining never means that there is no overlap.

## Where a curved wall keeps a seam `[topo.seams]`

A *wall* here is a largest connected piece of a body's boundary that lies
on one carrier and faces one way. A *seam* is an edge with the wall on
both its sides.

- **A seam stands only in a wall that winds round its carrier**, one that
  holds a closed curve which does not shrink on the carrier. There it is a
  cut that an author wrote on a member's wall, the rim where two members'
  walls meet, or the wall's one wrap edge. A wall that does not wind is one
  face, whatever holes it has and whatever cuts its members had
  (DESIGN [topology.conventions]).
- **A wrap edge that a cut leaves between two pieces goes**, whether the
  wall still winds or not. It was the seam of a face that closed on itself,
  and once that face is open no reader needs it.
- **Where two members' walls overlap they are one face**, so the place
  where one's copy ends inside the other is no seam. A Boolean's step knows
  it by what its result's faces hold: two that hold area of one input face
  are pieces of one face (`merge_faces::HeldInputs`), and they glue at that
  step. A seam is left only between member faces that no overlap links,
  which is a fact of the members and not of their order.
- **So the finished body says where a seam is, and no order of members
  does.** Whether a wall winds is known of the finished body alone: a wall
  that is open after one step of a fold can be closed by a later member,
  and a cut glued away in between would not come back. So the authors' cuts
  wait until the fold's last step (`merge_faces::WallCuts`). A step before
  it hands on an `Accumulated` body, which no door takes as finished.
- **A nested operation is finished by itself.** `(a ∪ b) ∪ c` settles the
  walls of `a ∪ b` before it reads `c`, so it can differ from `a ∪ b ∪ c`.
  That is the structure that its author wrote
  (DESIGN [operations.operators]).

Whether a run winds has one reader, the merge, and check 12 asks it by
running the merge on a copy. The run is glued on a trial, each edge that
only dangles goes, and each other edge left with the face on both its sides
parts the loop it lies in. The run does not wind where every such edge
parts one loop into two, and one of the loops then holds every other in the
chart. A face over a cone's apex holds it at a vertex, so an edge that ends
there stays, and its run with it.

*Not yet:*

- **The rule holds for walls on cylinders and cones.** A ball's walls, like a
  torus's (next), can still keep a seam by the order of the members: a ball in
  common with a wedge that reaches both its poles keeps the seam's piece at one
  pole or the other
  (`work/partorder/a-balls-common-part-with-a-wedge-keeps-its-seam-at-either-pole-by-operand-order.md`).
- **A wall on a torus is not under this rule.** The merge there glues what
  one step sees, so where such a wall keeps a seam can turn on the order of
  the members and on where a ring's own seam stood. A run that would glue into
  a cap with no vertex on its outline is left in its pieces, since a later cut
  that lies inside the wall can start only from an edge there: nearly any face
  on a torus can hold a small oval that crosses none
  (`work/borders/a-post-across-a-ring-caps-seam-gives-other-faces-by-tool-order.md`,
  which waits for
  `work/secttorus/a-cut-round-a-torus-cap-crosses-no-edge-and-refuses.md`).
- **A wall that was cut up and united again** keeps every rim where two of its
  pieces meet, so a rod in three thirds comes back with three faces on its
  wall. One face with one seam would be the maximal one, at a place that the
  carrier fixes, since nothing in three equal rims says which of them stays.
  An edge with one face on both its sides rests only as a wrap edge today, so
  a rim cannot be that seam
  (`work/borders/a-closed-wall-whose-members-overlap-all-the-way-round-keeps-a-rim-that-turns-on-the-order.md`).
  Two members' walls that meet along a full rim
  stay two faces likewise
  (`work/lathe/a-wall-on-a-carrier-that-is-not-simply-connected-keeps-the-period-skip.md`).
- **A wall whose members overlap all the way round** has no cut left that
  keeps it open, and stays two faces. Which rim parts them turns on the order
  of the members, and with it the names and sometimes the number of edges
  (`work/borders/a-closed-wall-whose-members-overlap-all-the-way-round-keeps-a-rim-that-turns-on-the-order.md`).
- **A wall with a slit closed at both ends keeps every cut that its members
  had**, though it does not wind. Glued into one face, it would have the slit
  as a hole of no width, and no reader takes a face with one
  (`work/borders/a-wall-with-a-slit-closed-at-both-ends-keeps-the-cuts-of-its-members.md`).
- **A spline wall that is not decided open** keeps every cut that its glue
  would leave with the face on both its sides, whether it winds or not
  (a run whose two records the step makes one, which can withhold an edge
  (`[topo.one-record.withheld]`), is glued by what that step sees, and does not
  wait for the last)
  (`work/topo/a-curved-merge-group-with-a-dangling-seam-refuses-as-period-closure.md`).

## One record per coincidence verdict `[topo.one-record]`

**Faces decided to be on one surface end on one surface record** (DESIGN
[coincidence.door]). Two records of one surface would be decided again
by each later reader, and could be decided differently. A verdict that
comes from structure is one record already.

- **`[topo.one-record.token]` Pair verdicts propose, and one reading of
  the class decides.** Each link of a chain can be within ε while its
  two ends are not. So nothing composes. The faces that the verdicts
  link are a *class*, with every fragment and same-record neighbour. It
  is read whole against each record that it wears. A record *holds* the
  class where every cell that would move is within ε of it, and so is
  each face's own description over the face's region. The cells are read
  with the readings of the write gate, so what passes here passes there.
  The reading mints a token (`one_record::mint`), and there is no other
  way to get one. Where no bound is found, it refuses. *Today's means*
  for a spline record: a face is read by the distance between the
  control nets, for a net of the same basis. Any other cell is as far
  from the kept record as the certificate that names that record says.
  Where a certificate names only the record that is given up, the
  distance between the nets is added to it. Where it names neither, and
  the edge has no pcurve on the face, it is read through another spline
  record that it names: that record's distance from the kept one is added.
- **`[topo.one-record.kept]` The first listed record that holds is
  kept.** The order is the act's own: a boolean lists A's before B's, a
  merge its first face's, an n-ary operation its members in order, a
  half turn its first cap's, and an import the file's. That a face
  outside the class wears a record too does not matter, since only the
  class's faces move.
- **`[topo.one-record.refusal]` A class that no record holds refuses**,
  as the input's fault (`ClassUnheld`). It names the worst cell and the
  two ways out: a smaller tolerance, or other geometry. Leaving out one
  link would be a guess at which. Every record is tried, so the order
  does not decide *whether* the class glues. *Not yet*: a spline
  record is chosen by the nets' gap alone, and a cell that then fails by
  its certificate refuses the class with no later record tried
  (`work/sectarms/a-class-refused-by-a-certificate-does-not-try-its-next-record.md`).
- **`[topo.one-record.act]` One act moves the faces**
  (`Body::one_record`), and only with a token. Each sense is restated so
  that the material stays on its side, stranded edges are restated, and
  every moved edge is certified at the usual gate, now or as the next
  clause says. The reading has
  already held each cell within ε, so a failure there is the kernel's
  (`OneRecordUncertified`). A blend's band whose support moves is
  described on the kept record and certified again in the same act, before
  anything is written; one that does not certify there refuses and names
  the blend (`BandUnrestated`), which is a limit and no defect.
- **`[topo.one-record.withheld]` An edge that the merge is about to
  delete is not described first.** Two faces left on one record no
  longer need an edge between them, and a spline chart may have no
  description to give one. So the merge's act takes the curve of such an
  edge off the body, and nothing can read it until its own class's
  surgery is over: no gate, and no other class, ever sees one. The body
  is then asked which of these edges are gone, and no step predicts it.
  One that is still there is certified where it rests, at the usual
  gate. If the gate refuses it, the merge refuses, naming the edge and
  both its faces. A class whose act withheld an edge is staged and gated
  whole, and any other run by run. The price is that a gate that refuses
  sets aside every run of the class that had merged, since it does not
  say which was at fault. A run whose own surgery refuses is still set
  aside alone. Which of two records is kept is by listing order, so
  where an edge outlives the merge and the two nets are different maps,
  one order skips the run and the other refuses: never a wrong body.
  *Today's means* are a `Withheld` that the merge settles, and a spline
  record: on any other the edge is certified as it moves. An act with no
  surgery after it, an n-ary operation's or a half turn's, certifies
  every edge. On a spline record it too states the image that the edge
  had, which the gate takes where it holds on the kept net.
- **`[topo.one-record.boolean]` A boolean** proposes pairs at its glue
  door, each read over both faces and every face that would move. A pair
  that fails there is not glued, and the stage that meets it refuses. Two
  faces shown apart have no meeting ([coincidence.booleans]), so the pair
  decides no coincidence, however near their surfaces, and moves nothing by
  itself. The output's merge then reads each class, by the operation's lineage
  and never by its records.
- **`[topo.one-record.nary]` An n-ary operation decides each class once,
  before its first step**, across all the members. Every step then sees
  copies of one description. So the order of the members cannot decide
  whether they glue.
- **`[topo.one-record.merge]` The merge is where records become one.** A
  run of faces and a glued class that share a face are one class. All
  are read before any is acted on, so none reads what another left. A
  curved run that cannot be merged still ends on one record. A half
  turn's two caps go through the same reading and act, on the verdict
  that their join is smooth. *Not yet*: a split's flush section and the
  chord join, which keep two records
  (`work/onedoor/split-and-chord-coincidences-leave-two-records.md`). An
  import does this to the file's faces before there is a body
  (`step_import`'s `one_record`).
- **`[topo.one-record.rest]` At rest, keys say what an edge is.** One
  record on both sides is a curve of that chart, and two records are
  their intersection. No value is read. *Not yet*: an edge between two faces
  of one spline record refuses where the wall turns a corner along it
  (`work/sectarms/a-spline-wall-with-a-corner-along-its-parting-line-refuses.md`),
  where it is no line of the chart
  (`work/sectarms/an-edge-inside-one-spline-wall-on-a-general-image-refuses.md`),
  and where it ends on a crease line
  (`work/sectarms/an-edge-inside-one-spline-wall-that-ends-on-a-crease-line-refuses.md`).

## Related pages

`docs/DESIGN.md` ([topology], [determinism]);
`crates/geom-brep/README.md` (curved geometry, offsets, shells);
`src/link/README.md` (the arguments behind the touch readings);
`crates/verbs/README.md` (queries); `crates/editor-core/ASSEMBLY.md`
(mates, and copies at rest) and `CHECKS.md`.

## Open

- A tangent line whose thin wedges are material, inside one result,
  should be two knife edges. No operation builds them
  (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`).
