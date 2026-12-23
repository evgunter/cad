# topo

`topo` is the B-rep topology crate. A **B-rep** (boundary representation)
describes a solid by its boundary — faces on surfaces, edges on curves,
vertices at points — linked by a **half-edge** structure (each edge is two
antiparallel half-edges, one per bounding face). `Body<T>` holds that in
typed generational arenas: scalar-free topology plus `T`-valued geometry
arenas, built only through the Euler operators (`docs/DESIGN.md` `[topology]`).
Above the arenas the crate carries the validation tiers, plane splitting,
the booleans and their contact lanes, the at-rest coincidence
census, the contact vocabulary, shell/offset surgery and the kernel query
seat. Orientation conventions are stated once, in `src/entity.rs`.
Determinism (DESIGN `[determinism]`): arena iteration is slot-index order, no hash container
feeds a decision, every walk is bounded.

## One home, by what the code is about `[topo.homes]`

A module's home follows its signature, tested in this order. Who else
reads it is never part of the answer.

1. **It takes no `Body` and no arena key.** It is a reading of a
   carrier or a carrier pair, so it lives in `geom-brep` (or `geom`),
   whichever operation first needed it. `geom_brep::curve_face::route`
   is the one table of how a curve span meets a face, and every door
   it names is built beside it.
2. **It reads or constructs over a `Body` and names no type declared
   under an operation's directory.** It is a reading of a body (a
   face's outward normal, a point against a loop, a corner's shape,
   which shells a piece keeps), a construction over one (the Euler
   operators, `join_edges`, the chord join), or surgery on one. It is
   a crate-root module or a `Body` method, named by what it reads.
3. **It names a type declared under an operation's directory.** It
   belongs to that operation (`boolean/`, `splitting/`).

An operation's directory is a leaf. Its `pub` items are its doors,
re-exported by `lib.rs`, and it declares nothing `pub(crate)`. Nothing
outside it imports from it, test code included, and neither operation
imports the other. A shared reading refuses in its own error type,
never in an operation's. A K name's prefix is the module that decides
the margin, never a caller's lane. The gate
`scripts/gates/engine-leaves.sh` holds this, and a red there means
that what you need belongs at the root or below.

## Where in the code

| Area | Modules |
|---|---|
| Arenas, entities, provenance | `src/body.rs`, `src/entity.rs`, `src/geometry.rs`, `src/provenance.rs`, `src/live.rs` |
| Euler operators | `src/euler.rs` (make), `src/euler_kill.rs` (kill duals), `src/euler_ring.rs` (rings/genus), `src/strut.rs` (a strut deleted from its face, for the merge and the Boolean's closing), `src/split.rs`, `src/movefac.rs`, `src/revert.rs`, `src/attach.rs` |
| Validation tiers 1–3, 3′ | `src/validate.rs` (`validate`, `validate_closed`, `validate_geometric`, `validate_pseudomanifold`), `src/edge_wedge.rs` (an edge's wedge read whole, which check 4 and the constructors share), `src/face_normal.rs`, `src/sector_face.rs`, `src/sector_shape.rs` |
| Coincidence census, at rest | `src/census.rs` (`census_and_certify`: the BVH pre-filter `Candidates`, the sweeps, the backing rungs, the confirm pass, the cross-solid backstop) |
| Contact vocabulary | `src/contact.rs` (`GlueClass`, `ContactPair`, `ContactRefusal`, `ContactFinding`, `CONTACT_RECOURSE`) |
| Contact verification (Door 1) | `src/boolean/contact_verify.rs` (`rest_pair_verdict`), `src/boolean/carrier_pair.rs` (the face-pair door); the carrier ladder it reads is `geom_brep::carrier_eq` (kind-generalized) and `geom_brep::plane_eq` (its planar arm) |
| Chart-region overlap (Door 2) | `src/chart_region.rs` (`chart_region_overlap`, `glued_pair_overlap`, `world_carrier`, `cylinder_pair_overlap`, `interior_witness`), `src/chart.rs`, `src/chart_iso.rs`, `src/pcurves/decision.rs` (`branches_astride_as`), `src/pcurves/lift.rs` (`lifted_images`) |
| The region a face or an edge can occupy | `src/cover.rs` (`face_cover`, `face_cover_toward`, `edge_cover`, `face_nearest`, `meet_within`): a face's carrier cover met with the trim constraints its one arm per kind proves, an edge's carrier cover over its span hulled with its ends, the ball where two covers meet within the band |
| A loop's position in its face's chart | `src/pcurves/lift.rs` (`Lift`): the chain of the loop's chart images, each moved by the joint elements summed along it (`src/joint.rs`), and the face's boundary in the chart, through a pole or an apex along the face's turn there. `Lift::read` takes the rows a finished body stores, with no band, and a missing row is loud; `Lift::decided` runs the mint's own walk at the caller's band over a loop or an open run, mid-operation, and stores nothing. The caller names which, and neither falls back to the other. Every window, hull and winding is a method on it, and so is every joint's chart point: where a row meets a column it is the meet of the two lines those images hold fixed, exact wherever both lines are, and elsewhere it is the image's value there. A reader that works in enclosures (the embedding certificate's door) reads a joint as one enclosure of that point and of both images' values there, so it holds one reading of a joint and never two to compare; it reads a run of images on one line, through joints off the chart's singular set and running one way, as one side, its line one enclosure of the lines its members state. A row or column image stores the line it holds and one map along it, and no ends. A chart closed in a direction states its period by its domain's two ends, so an image on one end moved a whole period lies exactly on the other. `decide_joint` is the one decision of a joint's branch |
| A face's rings in its outer loop's sheet | `src/pcurves_rings.rs` (`Body::face_lift`, `FaceLift`, `PlacedRing`, `RingPlacementError`, `place_ring`): each ring's lift moved by the one whole number of periods per closed channel that puts its first point in the region the outer loop's lift bounds, decided against the outer loop alone in the chart's cover. An analytic chart reads the point by the ray parity over the lifted rows' chart boxes, each clearance metered by the chart's inf-side arms; a spline chart reads it by its trim (`src/spline_trim.rs`), which places its own rings by the same rule. An outer loop or a ring that does not close in the chart, a ring no shift places, one two shifts place, and a spline trim that is not read (`SplineTrimGap`: a pending chart, no Bézier cells, a period stated but not decided, a lift that winds, a row moved by a period on a channel the chart states but does not decide closed or onto the twin sheet, an image with no piece reading, a box with no value, naming the ring where it is a ring's chain) each answer typed; the work bounds of both readers live beside the rule, and the ray parity both run is `src/chain_parity.rs` (`ray_parity_as` over each family's `ChainPiece`) |
| A point against a spline face's trim | `src/spline_trim.rs` (`Trim`, `bezier_cells`, `Patch`, `ring_decks`, `chart_side`): a face's loops in its spline chart as rational Bézier pieces, each ring moved into its outer loop's cover by the ring rule, and a query placed by the ray parity of its centre (`src/chain_parity.rs`), every piece decided clear of it in metres through the chart's inf-side arms over a window; the chart's Bézier cells, which meter the window's arms and the boolean's carrier walk (`src/spline_region.rs`), each box widened by its `f64` rounding; and the side a face's loops encode in the chart, their signed area (by the strip form a cylinder face's is read by where they wind a closed channel) metered to a lower bound on the region's metric mean width over tiles of the loops' window read in the chart's cover (`Tiling`), and decided as a planar loop's winding is (`chart_side`, check 6's spline reading) |
| A face's azimuth window on its chart | `src/chart_window.rs` (`face_azimuth_window`): the first-channel hull of the outer loop's lift, decided at the reader's band since its readers run mid-operation too, refusing in its own `ChartWindowError` |
| Chart cells against a face's region | `src/cell_region.rs` (`cell_region`, `station_region`, `near_region_lifted`, `Near`, `CellRegion`): a cell of a face's stored chart, or a connected set of its carrier read about a piece (every carrier point within a reach of an edge's stretch or a point, on a plane of a straight piece's projection), decided `Inside`, `Outside` or `Undecided` off the face's edges on their carriers and its point-in-face door. A set is read only where its piece is shown to lie within the reach of the carrier and the reach is under a quarter of the carrier's own, so that the set is one piece; a carrier whose chart has a singular point leaves it undecided. A cell is cleared of a stop by its ball, a set by the piece's own distance to the stop (a near run) less its reach; a set's one station is placed as a cell's centre is, and an answer on the trim itself is undecided. Both steps decide at the trim's certified error, where the face's edges carry one: the cell's ball clears each stop past how far it may lie from the face's carrier (an `Intersection` between analytic surfaces whose certificate's locus pair holds the face's carrier by value carries its locus band's zero; a line edge adds its end residuals, since the point door reads its chord; a vertex takes the greatest of its edges' there with their end residuals), and the centre is placed by the point door at a band whose top is the greatest such error. A stop with no such bound is cleared at the verdict's band: a scaffold, chart, mapped or tangent-intersection edge, a null edge, a lone vertex, an edge of a moved body (its locus is matched by value to the carrier it was certified on), and every edge at `Sym` or `Probe` (whose values are never the same). A face with any such stop, or whose chart has a singular point (a cone, sphere, torus or spindle carrier, a spline's collapsed side), places its centre at the verdict's band; `src/pcurves/tier3.rs` (`loop_windings`) |
| The clearance engine's body-level half | `src/clearance.rs` (`Side`, `Sweep`, `Candidate`, `Enclosure`, `EngineRefusal`, `min_separation`): carrier windows and the cell subdivision between two sets of faces, one fused sweep reading a pair against a lower bound, an upper bound or both (a band) with a caller's pair verifier, and the certified minimum-separation bracket the sweep suites read beside it |
| Plane splitting | `src/splitting/` (`classify`, `neighborhood`, `rules`, `insert`, `order`, `join`, `finish`, `section`, `containment`), `src/chord_join.rs`, `src/ring_path.rs`, `src/null.rs` |
| Shells carved out of a solid | `src/carve.rs` (`carve`, `single_solid`, `CarveError`, `NotOneSolid`): the sub-body a set of a solid's shells spans, and the one solid an operation's operand is read as |
| What the Boolean's join meets | `src/meeting.rs` (`PLANE_WALLS`, `plane_joins`, `meeting_recourse`, `CONIC_EDGES_RECOURSE`, `CONIC_OUTLINE_RECOURSE`): the face pairs the germ-pair join takes and the edge kinds every lane walks, stated once with the recourses that name them; the join's lane dispatch reads the same table |
| A key that did not resolve | `src/unresolved.rs` (`Unresolved`): the one statement of a dangling key, carried by `CarveError`, `FinishDesync` and `JoinError::Corrupt` |
| How far a face reaches | `src/face_reach.rs` (`face_extent`, `face_reach_from`, `face_reach_round_from`, `face_axial_range`, `cone_axial_window`, `cone_face_reach`): the lever arms read off a face's boundary, from a point, along an axis and against a cone's axis |
| Booleans | `src/boolean/mod.rs` (reduction, classification, `ReductionContacts`, `BooleanInputs`, the glue), `records.rs` (`ContactRecords`, `Contact`), `reduce.rs`, `vtxfac.rs`, `sectors.rs` (a slit's tip read as its face's full turn, `SlitTips`), `recl.rs`, `tables.rs`, `insert.rs`, `join.rs`, `finish.rs`, `zip.rs`, `slit.rs` (an edge lying in one of the result's faces, parted as the material decides, a glued slit's two edges merged across the sliver between them, and a face closed across the strut a slit's two edges leave where the result drops both walls), `ops.rs`, `nary.rs` (the n-ary union and intersect, and a cut's tool read as its material), `material.rs` (that cut read back to the tool's cells), `carrier_pair.rs`, `combine.rs`, `voids.rs` |
| Point and solid containment | `src/contain.rs` (`contfp`, `curved_face_containment`, `face_placement`, `ContainError`), `src/region.rs` and its arms `src/sphere_region.rs`, `src/torus_region.rs`, `src/ruled_region.rs`, `src/spline_region.rs`, `src/solid_contain.rs` (`point_in_solid`, `SolidContainment`), `src/rim_wedge.rs`, `src/surface_group.rs` |
| Instances, separation | `src/instance.rs` (disjoint graft), `src/separation.rs` (certified no-touch), `src/boxes.rs` (the certified-conservative boxes of faces and edges, `sweep_pad`), `src/separating.rs` (the narrow phase's separating axes, `apart`), `src/transform.rs` (rigid placement) |
| Shell and offset surgery | `src/shell.rs`, `src/replace_face.rs`, `src/offset_general.rs`, `src/offset_together.rs`, `src/offset_axial.rs`, `src/merge_faces.rs` — decisions in `crates/geom-brep/README.md` (OFFSET-DESIGN). `shell` and `shell_open` take a finished body (`AtRestBody`): their thickness is measured into the solid's material. `replace_face_offset`, `replace_faces_offset`, `offset_surfaces_together`, `offset_planes_together` and `offset_charts_together` take construction state (`Body`), tier 2 in and tier 2 out: their argument is a distance along each chart's stored normal, which no face's sense decides, and `shell` runs them over a clone mid-construction. Their result becomes finished only through `AtRestBody::validate`, where an inside-out result refuses `NegativeVolume`. A move that carries a face through its neighbours inverts the body too, and refuses there on the rings it leaves outside the moved face (`RingOutsideOuter`) |
| Queries, read-back | `src/query.rs` (the EXACT/DECIDED atoms and `rim_of`; `crates/verbs/README.md` S1), `src/readback.rs`, `src/props.rs` (mass properties, `AtRestPolicy`), `src/ray_walk.rs` |

The census's sweeps and backstop examine only pairs whose padded boxes
overlap. The pad is at least escalate + 2·zero, so a pair the boxes
prove apart is decided apart by the box answer alone: no carrier-stage
escalation or refusal is raised about it.

## Contact census and glued contact (the CONTACT-DESIGN clauses, C1–C8)

These ids are the contact-design clauses; the curved-geometry design in
`crates/geom-brep/README.md` has its own C-numbers, always cited
qualified (`CURVED-DESIGN C7`).

Setting: two bodies whose boundaries touch, at rest or as boolean
operands. Three objects carry the design:

- the **census** (tier 3′, `validate_pseudomanifold`) finds every
  cross-entity coincidence;
- a **glued pair** is two faces an operation's glue door decided one
  carrier, or tangent along a locus, under the class that makes them
  (C4);
- a **decision** (`Coincidence`, `crate::coincidence`) is a
  coincidence an operation decided from values: which two of its
  inputs' cells, what relation, where, and the margin read;
- a **record** (`ContactRecords`, one list of unordered pairs of the
  body's cells) is a touch a result body carries, citing the decisions that back it (`Cites`):
  rows of the producing operation's own coincidences
  (`Backing::Decided`), or a record of an input it carries in
  (`Backing::Carried`, which cites its own). A record cannot be built
  without one that names a row its door returns (D1 (ii)): row `k` of
  the rows the gate hands back beside the body (a Boolean's
  coincidences, a `⊔`'s census rows, numbered from 0), and a gate
  refuses a record that cites past them.

The coincidence ladder (D10): at the Boolean, a margin decided Zero
glues, and the decision is recorded where the two faces meet, at a
point, an edge or an area (`crate::coincidence`), for the document's
`unproven-coincidence` lint; a margin in band refuses, with nothing to
bridge it; structure is decided at the document's door, not here. At rest,
certification runs both ways: a record with no witness is
`StaleContactDeclaration`, and a touch no record backs between two
solids of one group of the body (one op's result, one copy) is
`UnrecordedContact`; within one solid it is the embedding question's
to refuse (DESIGN `[topology.tiers]`), and the census reads a solid's
own cells only where a record names them — and between two groups (two copies, two imported instances)
the census records it, a row of its own Zero and a record citing it,
which its next pass confirms like any other (`record_at_rest`, D1
(iii)).

**C1 — Classification of the pair germ.** At p ∈ ∂A ∩ ∂B interior to a
face of each, write each boundary as a graph h_X over its tangent plane
along the outward normal n_X (material below) and II_X := Hess h_X(0).
The classes:

- *transverse crossing* — n_A, n_B independent; interference at rest;
- *aligned tangency* — n_A = n_B; always local material overlap, so
  containment or interference, never contact;
- *opposed tangency* — n_A = −n_B, with separation s = h_B − h_A and
  relative form II_rel = Hess s = −(II_A + II_B), sub-classed as
  *point touch* (II_rel ≻ 0), *curve touch* (rank-1 kernel, s ≡ 0 along
  a witnessed curve, κ_rel the positive eigenvalue), *conformal* (s ≡ 0
  on a patch), *crossing touch* (indefinite; interference) and
  *degenerate residue* (in-band κ_min with distinct carriers; escalates);
- *interference* — the regional class.

Every class boundary is a trilean at a stated order (1: normal
independence; 2: sign/rank of II_rel; ∞: conformality, decided
structurally); nothing is classified by proximity. The second-order arm
in code is the transverse κ_rel of the jet schedule
(`contact_verify::tangent_pair_relation`, `sectors.rs`'s second-order
lump). No test of II_rel's indefiniteness over all tangent directions
exists, so a tangency indefinite only off the sampled direction is
missed, not bridged.

**C2 — Representation boundary.** *Identity lemma:* for the analytic
kinds, two surfaces agreeing on an open patch agree as loci, so every
true conformal contact is same-carrier contact. For piecewise-rational
carriers the guarantee is per knot-span, and a span-partial coincidence
escalates. Conformality is decided by the carrier ladder's margins over
the consumed extent — Zero is one carrier, in band escalates — never by
sampled proximity. Identity is at the
locus level: two descriptions of one locus may differ as charts
(`u_ref`, seam), which C3's chart authorities answer for.

Two faces of two solids are read by the embedding question, around the
ties between them, and each shell of either solid is decided outside the
other (DESIGN `[topology.tiers]`, "Two solids of one body").

**Where the code stands against that today.** The question is asked of
one solid's faces only. Between two solids the census runs a face-pair
procedure: exclusion, structural rung, record rung, definite
separation/crossing by geometry, in-band ⇒ escalate. The exclusion step
is `census::sweep_cross_solid_backstop`, which cannot clear two curved
faces that meet
(`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).
A cross-solid pair with a curved side clears only

- on a definitely-positive separation margin between certified reach boxes
  (`face_reach_in`), read along each world axis and then along the
  directions that turn with the pair: the axis between the two faces'
  anchors, either face's normal where it is planar, the offset from
  an axis or centre either face proposes to the other's nearest boundary
  segment point (`census::depth_gap::toward`), the normal of each arc's
  chord in its conic's plane on either face's boundary, and the line
  between the two faces' carrier axes or centres
  (`census::depth_gap::across`). Along these turned
  directions only (`separating::apart_by`), not the world axes,
  a sphere face is taken to reach no further than its boundary at an
  end whose pole the face places definitely `Out`
  (`cover::face_cover_toward`, the sphere arm's pole-side cut); or
- on a definitely-positive gap in depth (the distance from an axis
  line, a centre or a circle that either face's carrier or a conic on
  its boundary proposes) between one face's least depth and the
  other's greatest, each bounded through the face's cover, and on a
  plane its boundary's (`census::depth_gap`): the nested walls,
  bores and plugs no direction separates, or
- for two planar faces, where each meets the other's plane, read in
  that plane to the band's Zero (`census::in_plane`): on one carrier
  the Door 1 reading decides Zero, every edge of one apart from every
  edge of the other along a direction and a vertex of every loop of
  each placed definitely `Out` of the other; or, one face standing on
  the other's plane, none of it decided below, its arcs definitely
  above and its slope there decided past sin θ = ½, each of its line
  edges with an end on that plane apart from every edge of the other
  face and each such end placed `Out` of it, which puts its section
  within twice the zero threshold of those edges, inside the pads: a
  block in a plate's reflex notch, its base in the plate top's plane
  and its walls standing on it, which no direction or depth parts, or
- where the pair meets, by reading each meeting's sides: along one line
  between planar faces by tier 3′'s wedge reading (two coincident edges,
  an edge lying in a face) where no sheet it levers at an edge's length
  runs shorter than that, and otherwise by the touch analysis, which
  reads planar faces,
  and a sphere or cylinder face holding the touch point strictly inside
  it, with nothing else of its solid there, as its carrier's side
  (`topo::link`'s `Round`) against the other solid's planar link: any
  other touch a curved face takes part in refuses (`TouchUnreadable`) —
  it never decides a Rest or a crossing there. No body reaches the round
  reading yet: the round face and a planar face of the other solid
  through the touch clear neither on separation nor on depth, so the
  pair refuses `CensusUndecidable` before any touch of it is read
  (`census-cross-solid-curved-pairs-undecidable-on-shell-results`);

and refuses `CensusUndecidable` otherwise. Within one solid, two
distinct-key curved faces touching along a tangent locus through both
interiors with no record backing them are a meeting no tie states,
which the embedding question refuses (DESIGN `[topology.tiers]`); the
census reads such a pair only where a record names it. Two faces of
one solid sharing no edge, on distinct carriers whose closed-form
tangent line runs through both, are read on the lane that confirms a
two-carrier face–face record, where a material crescent is
`CuspEdgesMissing` (C4).

A record licenses a coincidence, never a side, nor a pair of faces: no
record excuses a meeting or a face from being read. The sides are read
at every curve and area two solids share, and a shell that shares only
points with the other solid is placed by one decided point of it
(DESIGN `[topology.tiers]`).

In the code today every meeting between
two solids — found unrecorded by a sweep, named by a record, or backed by
a recorded face pair — is read for sides, along one line between planar
faces by tier 3′'s wedge reading where every sheet it levers runs at
least the edge's length, and elsewhere by the one touch analysis, and
the pair clears only when each meeting reads Rest. A touch at a point is read
once for the solid pair and the point, each side the solid's link there
— every face of it at a vertex on the point's keys, or tied to the
point by a record or a finding — and every meeting at the point shares
that verdict. A point two solids share a key at is read whether or not
anything names it, and an undecided reading there refuses. A record's certificate licenses
only what it checked (a patch record's opposed conformal interface; a
vertex record's coincidence).

Refusals are typed with `CONTACT_RECOURSE`: move the geometry so the
faces clearly touch or clearly part. There is no tolerance arm, since
no setting moves a glue.
Invariant: no flag, mode or setting moves a glue — the Boolean glues
what its margin decides Zero under every setting, and the lint reads
what it glued.

**C3 — Record granularities.** Every granularity cites its backing
(the preamble's decision); a vertex record cites the vertex identity
the reduction decided (`DecisionSite::VertexFusion`), and a pair a
chain of such identities implies cites every one on each shortest
chain.

A record's kind is its two cells' dimensions; the face-level kinds
are edge–face and face–face pairs, and the census reads which touch a
pair is from the two cells' carriers:

- A **curve touch** is certified by the jet schedule along its locus
  (coincidence within ε, normal opposition within ε·κ_rel, κ_rel
  definitely positive, hull bounds between samples). For an edge lying
  in a face the locus is the edge's carrier; for a face–face pair on two
  carriers the census derives it from the carriers, on the closed-form
  lane the deciding operation used, and refuses typed where no such lane
  exists. Its endpoints are bounded by vertex records or the locus's
  closure; an unbacked bound is `UnrecordedContact`.
- A **point touch** is a pair of any two cells whose interiors meet at
  isolated points without crossing (a circle on a plane, a sphere on a
  plane, two circles kissing). For a cell on a face, or two spheres,
  the census finds each point on the closed-form lane of the two
  carriers, refusing typed where none exists, and certifies there
  coincidence within ε, the point strictly inside both cells, and
  κ_rel definitely positive; in band escalates. Two edges kissing,
  one of them curved, are found by the curved-edge lane's bisection
  search over both spans, which certifies a point on both edges'
  interiors.
  Whether the solids cross at the point is the touch analysis's
  reading of the faces around it.
- A **patch** is a face–face pair on one carrier, backed by a
  `SameOpposite` decision (for a mate's patch, the at-rest
  census's `CensusAtRest` row; the mate places and never checks):
  carrier identity by the carrier ladder (a margin
  decided Zero), senses opposed
  (aligned coincidence is contradicted), and definitely-positive trim
  overlap in a shared chart — exact on the planar trim inventory
  (`chart_region.rs`), typed elsewhere (`NonPlanarTrim`, `ArmUnbounded`,
  `SeamBranch`). Empty overlap ⇒ stale; in-band ⇒ escalate.

The shared chart comes from one of three authorities, tried in fixed
order (`glued_pair_overlap`):

1. one chart, where the two faces have one: one key, and, for the kinds
   the two authorities below do not serve, two bit-identical
   descriptions (`declared_chart`). A point scalar can read two
   descriptions bit-identical and an enclosure with width cannot, so a
   planar or cylinder pair under two keys takes the authority every
   scalar asks;
2. for a recorded **planar** pair, the shared world carrier: one plane
   description taken as the representative frame. This is legitimate by
   the frame-invariance lemma at `world_carrier` (both chart maps are
   isometries, so every quantity the area machinery consumes is
   Euclidean-invariant), and is gated by `carrier_agreement`, which
   meters the descriptions' disagreement over the pair's own boundary
   vertices;
3. for a recorded **cylinder** pair, the certified everywhere-within-ε
   enclosure (`cylinder_pair_overlap`): one description's trims carried
   across the exact affine chart relation, the angle folded to one period
   through `periodic_branch`, gated by the `chart_region_cyl_*` rows.

Every other cross-description recorded pair refuses `ChartDivergence`.
The claim earned is *certified everywhere within ε*, never exact
(`Ok(Zero)` means `|m| ≤ zero`). Invariant: certification strength
equals its skeleton; a contact of order k > 1 has no record type and
refuses. Area sampling is rejected (it can miss a trim hole).

**Continuation.** Two faces, one from each operand, on one carrier with
their senses ALIGNED are a *continuation*: one surface carried on,
whether the two abut along a boundary curve or overlap on a patch. The
kernel derives exactly which.

A continuation is not a contact: a record and a census reading speak
`Rest` or `Tangent`, and a boolean glues a pair as a `GlueClass`, which
is `Rest | Continuation | Tangent` (a glued pair carries its class as
one, `ContactPair`). No mate states a contact; at rest two flush
walls carry no contact,
and their alignment is the flush pair the at-rest census records
(DESIGN.md [assertions]). A glued `Tangent` is the tangency of two distinct carriers
along a locus the witness lane certifies, and says nothing of the
materials: whether the pair is a contact (a void crescent between the
sheets), an overlap (a crescent both materials fill), a seam or a nested
touch is read where it is consumed, by the lump and by the wedge of the
result's junction (C7). `GlueClass::Tangent` is the record's class too. A crescent the materials of two distinct solids share is
interference between them (C6), not a contradicted contact; a crescent
one solid shares with itself at a point touch is that solid's own
material, and legal. Inside one solid a shared crescent along a line
is a missing edge, the op's defect (D1 tier 3's cusp edges).

Verification is `Rest`'s carrier rung with the sense bit reversed:
carrier non-contradiction through the kind ladder, senses aligned as an
exact bit. Opposed senses contradict it, as aligned senses contradict
`Rest` at every door. A union merges a continuation its margin decides:
the merge stage reads the glue's record of the pair and measures
nothing again (D10). The lump keeps the first-written operand's copy of
the coincident region, A's, where A's face plugs a hole of B's as
anywhere else; the merged face wears the record the class reading keeps
for the class the pair lies in (`[topo.one-record.kept]`), which the act
moves A's copy onto where it is B's.

**Seam.** A *seam* is a junction of the result whose material wedge is
π: two faces on distinct carriers joining G1 along a curve. It is read
on the result, not glued on the operands: the boolean glues the two
faces' tangency (`Tangent`), and the op and the membership decide which
edge the result carries on the locus. One tangent pair can leave a seam
under one op, a knife edge under another and no edge under a third.
Where both faces end on a rim, the pair is a `Junction` (C4) when the
routing reads the π seam with the faces leaving on opposite sides and
each operand's own rim edge is a convex crease. The zip leaves a seam,
carrying the rim edge's own description where it rests:
`TangentIntersection` where the jet is determinate along it (`|κ_rel|`
certified bounded away from zero over the edge), the pair where it is
not (a bend whose `κ_rel` crosses zero on the edge, at a station or
between them), its bend under-determined. Any other rim is read as a
tangency along its circle, the table first and the routing after a
touch (C7). A G1 joint authored inside one
profile is the structural form of the same fact.

**The crossing layer's one-sided cover.** An edge touching the other
operand's carrier — a root at an end, its interior uncertified — is
recorded at its endpoints only when the edge's parent carrier is
certified to lie in one closed side of that carrier. The crossing
layer decides no tangency itself: the cover's sources are the glue
door's records, and an operand's own tangent edges certify nothing
across operands.

*Sources.* That certificate comes from exactly these glues of the
parent with the target: a verified `Rest` (residual ≡ 0), a verified
continuation, a glued `Tangent` (along a line from the witness lane, or
along a circle a coaxial pair's pose reading certifies
(`geom_brep::coaxial_tangent`), each a global side by its own contract;
along a rim, as below), or a rim junction. Where a face across an
operand's own edge described `TangentIntersection` touches the other
operand along a line or a coaxial circle, the glue door glues that
touch: the one-profile capsule's half ball and the wall of a coaxial rod
reaching past its joint are glued tangent along the joint circle.

*Which tangencies count.* A `Tangent` or a junction along a rim is a
tangency along a curve, and the condition asks for a certified side,
not a local touch, so it counts only where such a tangency is a global
side for the two carriers' kinds (`boolean::tangency_certifies_side`):
plane–cylinder, cylinder–cylinder, cylinder–sphere, plane–torus and
sphere–torus. A torus with a cylinder or with a torus does not count.
The exclusion is conservative because the condition is read per pair of
KINDS: a cylinder coaxial with a torus (radius `R ± r`, tangent along an
equator) does lie on one side of it, but a straight tube leaving a
torus's end meridian G1 crosses its continuation, and the kinds cannot
tell the two apart. A tangency glued along a coaxial circle is not read
by kind: the pose that certified it is the coaxial one, so it counts in
both directions.

*Reading the side.* Which side the certificate holds is read off the
parent face, and an endpoint off the carrier is eventless only on that
side. It is never read from values: a root verdict of "tangent" is a
band decision, so a graze within the band refuses, and an exact tangency
is reached only through a glue.

*An end on a junction's rim.* Where an edge's parent face and the
target face were glued a junction on a rim (C4's `Junction` row: both
end on it, leaving it on opposite sides) and the edge's end lies on that
rim (decided Zero, `junction_end_on_rim`) inside the stretch the two
faces were glued over (`junction_end_in_extent`), the end's root on the
target's carrier is the junction's, and no cover is claimed. The
end-root door (`geom_brep::curve_face::end_root`) reads a line or a
circle against a plane, a cylinder, a sphere, a cone or a torus; it
composes the carrier from the end with the target's canonical form and
decides the root's order: the least coefficient decided nonzero, a
coefficient decided Zero stepped past and charged at the zero band's
width, one in band refused (`BooleanDecision::JunctionEndOrder`). It
then certifies a window past the end that holds no root but those the
dropped terms can move, within the window's spread of the end. The
window is read against a pivot term from the order up, the first that
holds: every term below the pivot is dropped, a coefficient past the
order charged at its value plus the band's width at its power, so no
verdict is read on it. A higher pivot is reached only where the order's
term is small against its tail, as near a point where the two carriers
curve alike across the rim: there the edge meets the target's carrier
again close to the end and stands within the band of it in between, so
no window short of that root clears, and the spread holds it instead.

*The junction's side.* A root inside the spread is off the target face
once the edge stands on its own face's side of the rim beyond the band,
since the target face lies on the other side. The edge's departure from
the rim is signed, its component along its face's inward conormal there,
and the side margin (`junction_end_side`) is that departure's lead over
the spread less the edge's bend over it and the rim's exact offset where
it reaches the spread's tangent coordinate, decided Positive (in band,
`BooleanDecision::JunctionEndSide`). The margin is read under two
premises, each proven over the spread: the target's carrier is one graph
over the junction's tangent plane there (`junction_end_reach`: the
spread at most half its least radius of curvature, a cone's taken within
the reach and short of its other nappe), and the spread is short of the
rim's radius (`junction_end_rim_reach`). A root nearer the end
than where that margin clears the band lies within the band of the
target face's boundary, not necessarily at the vertex, and is the touch
the vertex's own placement records. No window, a premise not proven or a
side not held refuses `JunctionEndUnread` with `Window`. The window is
read, at every pivot, only where nothing but the rim bounds the target
face on the edge's side within the spread
(`junction_end_boundary_clear`): the rim's own edges pass; an edge
leaving the end passes where it holds the target's own side of the rim
out to `1.25σ` and its carrier's distance floor clears the spread past
that; any other edge passes where its carrier's distance floor clears
the spread, and a lone vertex where its distance does. Anything else
refuses `JunctionEndUnread` with `NearBoundary`. An end where the glued
stretch stops is read only where the target face's corner there is
decided within π (`junction_end_corner`), since only then does that face
lie on its own side of the rim's tangent; a reflex or undecided corner
refuses with `ReflexCorner`, and an end where two stretches ridden
opposite ways meet with `OpposedStretches`. The rest of the span is the
root doors' as any span's, so a root of the carrier there is found and
placed in the trim: a straight tube leaving a bend G1 does meet the
bend's carrier again, off its face. A carrier or a surface the door has
no lane for refuses `JunctionEndUnread` with `NoLane`, and a closed edge
with `Closed`.

*Touches inside the edge.* A covered edge whose parent was glued
`Tangent` along a locus meets the partner's carrier only where it meets
that locus, so a touch inside it is read there, as two curves' meeting
(`touch_on_glued_locus`), and split and recorded as a vertex on the
locus is; the edge join takes the split back where nothing makes it a
corner. Otherwise a covered LINE touching a cylinder or a
sphere inside the edge is read again on the edge's fragments once both
sweep directions have run: where the other operand has a vertex at the
touch, whether it builds does not depend on which operand is A, and with
no vertex there it refuses in both orders. A covered conic with no end
on a sphere, cylinder or torus carrier, its interior unread, is
deferred the same way (`Placement::declared`), and the settle stage
reads its fragments. A fragment with an end recorded on the carrier is
then read at its ends only. That is sound where the cover admits at most one touch per conic,
as a circle meets the ruling of a cylinder × cylinder tangency once,
and it is not sound where it admits two: a plane tangent to a cylinder
holds a circle that meets the ruling twice, and the touch inside the
fragment goes unrecorded
(`covered-endpoint-arms-read-a-non-convex-touch-at-the-ends-only`). A
covered line against a torus or a cone, and a covered conic against a
cone, keep the refusal where the touch is inside the edge. Two tubes
tangent along one's seam build in either order without the edge–face
record of the seam's span in the other wall
(`a-line-edge-in-a-curved-faces-interior-is-recorded-at-its-ends-only`).

*Edges lying on the carrier.* An edge decided to lie identically on the
other operand's carrier is an ON event under the reduction's trilean
(exactly-on ⇒ ON, in-band ⇒ escalate), as an edge lying in a partner's
plane is — provided every surface of a face it bounds is decided
distinct from that carrier by the carrier ladder. Where the ladder does
not decide a parent distinct, the cosurface question keeps its door.

**C5 — The signed gap.** For a recorded pair on same-kind carriers with a
shared mating frame, g is the carrier-relative signed offset of the
inner face's touching point from the outer face's carrier, along the
outer face's outward normal, each face read on its material side:

- parallel planes: the separation along the outer face's outward
  normal;
- two spheres, or two cylinders on parallel axes (skew axes refuse):
  the inner carrier's point that touches the outer at a tangency, its
  nearest point to the outer's centre where the two lie apart, its
  farthest or its nearest where one is nested in the other (a pin in a
  bore reads r_b − r_p − d, a ball in a socket R − r − ‖Δc‖);
- a plane and a sphere or a cylinder: the round carrier's point
  nearest the plane.

**g = 0 is a touch. Over an opposed pair (each face facing the other's
material) g > 0 is clearance and g < 0 interference, and g reads the
same whichever face is the outer. Over an aligned pair (both facing
one way: a flush pair, an aligned tangency, two rods nested) the sign
says which face stands outside the other, positive where the inner
stands out of the outer's material, and swapping the faces negates
it; it is neither clearance nor interference.** The census
classes are the strata of g's zero set: g = 0 with structural frame
sharing is `Rest`; g = 0 with an offset frame is an internal point/curve
touch. So the conformal limit is reached by structure, never by g
drifting to zero. Under structural frame sharing g is linear in the
radii; with independent frames it carries the norm kink ‖Δc‖ at Δc = 0
(Clarke subdifferential the closed unit ball; the `Dual<Interval>`
straddle-hull treatment). Built as the document layer's
`MeasurePrimitive::Gap { outer, inner }`
(`crates/editor-core/src/measure.rs`, evaluated in
`crates/editor-core/src/eval/measure.rs`), argument order the role,
authored rather than inferred; what the values decide is the
configuration the two faces meet in. Between a vertex or an edge and
another cell, g is how far one cell stands out of the other's
material, read as the reading cell's link, the directions entering
its solid at the point (a face's, the side of its carrier its material
is on): the signed distance to it, negative inside. The
higher-dimensional cell reads, and of two edges or two vertices the
outer. g is zero where the cell rests on it (the arms are that
module's table).

**C6 — Interference fits.** No class states a fit; what an
interference fit asserts is stage 5's question.

The backstop's containment arm decides the nested-instance class by a
material test — a nested placement sharing no material clears; an
instance with a vertex inside another's material is
`ValidationError::InstanceInterference`, a face of each on one plane,
cylinder or sphere, facing the same way and sharing interior, is
`ValidationError::SameSideInterference`, and a touch whose local
analysis decides the two materials meet there is
`ValidationError::TouchInterference` — and nothing admits an
interference. Between two copies at rest the at-rest check reads those
verdicts, a pierce, a same-side crossing and two coincident edges'
overlapping wedges as interference evidence (ASSEMBLY A5
*Interference.*), quieted by a one-sided `Gap` assertion at the overlap,
and by nothing else. Invariant: inside one body an interference is
always a typed error, and at rest between two copies it is always a
finding (ASSEMBLY A5 *Interference.*), loud unless an assertion at its
site quiets it; no blanket "disable interference checking" exists.

**C7 — The join lane.** At the curved coplanar-lump sites (`vtxfac.rs`,
`recl.rs`) a tangent pair the witness lane decides (the
glue door, `boolean/glue.rs`), whichever side its materials lie on, or a
`Rest` its margin decides, descends to second order (`sectors.rs`: the
sector's relative transverse curvature signed against the other face's
outward normal, the pair's sense bit bridging an exact zero). The join
discards each side of a conformal contact whole, on any carrier the
ladder certifies, and its finish fuses the two solids along the seam
once, so at full engagement union volume is the operands' sum.

A rim with a determinate G1 jet carries `TangentIntersection`. Rim
routing reads the material wedge of a junction, an edge of the result
that both tangent faces bound, because two tangent faces at a rim are
two different things: one wall continuing, which is a seam, or a pinch,
which is a cusp or a slit. Read
first, as the junction's test: π with opposite departures and both
operands' rim edges convex ⇒ a `Junction`, whatever its bend; anything
else ⇒ the rim is read as before, by the tangency table along its turn
and, after a touch, the routing: π ⇒ smooth seam; 0/2π ⇒ the cusp
family; stations that disagree, or a spline face, refuse
(`TangencyUnsupported`). A rim the table reads in band on its second-order
row, where the routing reads the seam with both faces leaving on one side
and κ_rel decides both signs round the rim, is an overlap beside the rim,
not a contact, and refuses `RimOverlapArmUnbuilt`. A wedge-0 junction along a line
locus builds through the ON-edge lane and passes tier 3 on its jet
(κ_rel determinate); `BooleanError::RimCuspArmUnbuilt` remains where no
locus arm exists. A tangent locus is a curve along which two distinct
carriers meet with their normals parallel, whatever its shape; it is the
curve the pair's section reading certifies where it decides the carriers
tangent. A piece of it is a stretch along which κ_rel keeps one definite
sign and each of the two faces either holds the piece in its interior or
ends on it. A piece ends where the locus ends, where a face's boundary
meets it, and at a neutral point, where κ_rel vanishes: there a second
branch of the pair's section crosses the locus, the sheets cross beside
it and their sides swap, so a neutral point is a node of the section and
a vertex of the result, and each side is its own piece; the crossing
branch is an ordinary section curve, built by the section lane or
refused typed by it (`RimOverlapArmUnbuilt` and its kin). Along a piece
the sheets do not cross, so the plane normal to it has four sectors
(under both sheets, over both, and the two crescents between), and each
op leaves on the piece what the result's material in those sectors
gives (D1 tier 3):
- material on both sides with void crescents is a touch: no junction,
  each operand keeps its own cells, ∖ returns the operand, ∩ is empty,
  and ∪ is two solids (D1's pieces), or one solid pinched along the
  piece where the two sides are one piece elsewhere, carrying the
  touch's record. The touch is recorded as any pair whose interiors
  meet, citing the glue's tangency decision: edge–edge where both faces
  end on the piece, edge–face where one does, face–face through
  interiors, each confirmed by reconstruction from its bounding vertex
  records and bounded by the records of the cells its ends lie in; a
  locus that closes has no ends, and its record stands whole;
- material in the crescents alone is two coincident cusp edges, wedge
  0, one per crescent, and no face–face record;
- where one sheet bounds the result, its face runs through and the piece
  carries nothing;
- where both faces end on the piece and bound the result, the piece is
  a junction read by its wedge (π a smooth seam, 0 a knife rim), and a
  wedge-0 junction builds through the ON-edge lane and passes tier 3 on
  its jet.

A touch at an isolated point is the same reading with no edge to cut: a
record, or nothing. A piece whose κ_rel is not definitely signed away
from its ends escalates. The section reading certifies the locus of a
plane and a cylinder, of two parallel cylinders, and the circle about an
axis two carriers share; a tangency along any other curve, a locus with
a neutral point, and a result form no arm builds refuse typed where they
are met, and none is left unglued for a later stage to meet as a graze
read from values.

The same substrate is the at-rest door: `validate_pseudomanifold` with
the records the census confirms (`record_at_rest`) in
`ContactRecords`, no boolean, no zip.

**C8 — Ratification boundary.** Refusals are typed per class and retire
per table arm, never wholesale; `CensusUnsupported` and
`CurvedBooleanUnsupported` name the C4 recourse vocabulary. A tangent
pair the witness lane has a locus for is glued, so it never meets
`CurvedBooleanUnsupported`, which remains the refusal outside the lane. Still open:
NURBS↔analytic same-locus recognition; kinematics (records are
geometric; mate solving is not here).

## The body, its operators and its tiers

How `topo` keeps DESIGN `[topology]`. This is the text DESIGN held
before the rules and the mechanics were split (2026-10-17), verbatim
except for its profile, sweep and parameterization paragraphs, which went to those crates' pages, the wired-arm list, which is `boolean::section_table`, and "The embedding question", which came later. Bracketed ids (`[topology]`, `[coincidence]` …) are `docs/DESIGN.md`'s clauses.

- Topology entities (`Solid / Shell / Face / Loop / HalfEdge / Edge /
  Vertex`) live in generational arenas and reference each other by
  typed IDs — never pointers. A B-rep is a plain value: cheaply
  cloneable, serializable, diffable, validatable. Realized as Mäntylä's
  half-edge structure in typed arenas: an `Edge` is two antiparallel
  half-edges, the mate computed and never stored; the empty loop is a
  typed `LoopBoundary::Empty | Cycle`, so every half-edge field is
  non-optional and the sole `Option` in topology is the vertex's
  emanating half-edge. A face's outer loop is excluded from its ring
  list (`outer ∉ rings`), so rings coincide with the Euler–Poincaré
  r-term.
- **What a loop that is not a cycle means** is a property of the loop
  and of the question asked, never of the reader asking it. A torn loop
  (a walk that does not close, a key that misses) is a broken link, not
  a boundary. A lone-vertex ring is a point on its face's boundary that
  bounds no area. A lone-vertex outer loop (the `mvfs` skeleton) is a
  face with no outline, which every question about the face's region
  refuses. `live.rs` states this once, with one facet per question, and
  no reader re-decides it.
- **Manifold solids only.** Non-manifold (radial-edge) topology is added
  only if sheet/wire bodies demand it.
- Topology is built **exclusively through Euler operators**: a small
  closed set of primitives that provably preserve the Euler–Poincaré
  invariant. Each operator debug-asserts its postcondition — a per-call
  instance of the soundness theorem, never a semantic gate on
  intermediate states. The postcondition has two halves and they are
  paid at different rates: the operator's declared arena delta is O(1)
  and is checked at **every call**, while the whole-body tier-1
  re-derivation is O(body) and is checked **once per public door**, at
  the door's end, over the state the caller will see
  (`work/perf/d1-per-op-tier1-sweep-price`, Ev, PR 2305). An operator a
  consumer calls directly is itself a door and sweeps there; one inside
  a composing door's surgery scope leaves the sweep to that door. The
  guarantee is unchanged — every public mutation path preserves tier 1,
  checked at every observable boundary — and an opt-in
  `topo/per-op-postcondition` feature restores the per-operator sweep
  to name the operator behind a door-level failure. **One class needs
  the scalpel rather than merely benefiting from it**: a corruption an
  operator introduces and a later operator in the same door repairs is
  invisible at the door, because the state the door hands back is
  sound. The door-level check is a claim about that state, not about
  every state the door passed through, and the ruling's "caught one
  door later" is exactly that trade. "Exclusively" is
  realized: the operator set is the only public construction path; raw
  insertion is crate-internal test scaffolding.
- **Touching via distinct entities is a typed success** validating at
  tier 3′ ([topology]'s representability boundary). Silent splitting into separate manifold bodies is rejected as
  inexplicit; any future split behavior is an explicit ratified
  operation the user invokes, never a fallback.

**Topology conventions.**
One rule, from which everything else is a
corollary: walking any loop in `next` order with the face's outward
normal toward the viewer, the face interior lies to the **left** of
every half-edge. Corollaries: outer loops run counterclockwise viewed
from outside and rings clockwise; an edge's two half-edges are
antiparallel (`end(he) = start(mate(he))`); `Edge::he_plus` defines the
edge's intrinsic direction, and curve geometry MUST agree — increasing
curve parameter runs from `start(he_plus)` to `end(he_plus)`, pcurves
and per-face traversal senses derived from that, never stored as peers;
the vertex-orbit step `next(mate(he))` visits a vertex's outgoing
half-edges **clockwise** viewed from outside. Transcription hazard:
GWB/Mäntylä's diagrams orient face boundaries clockwise viewed from
outside — mirrored relative to us — so figures, argument orders and
traversal idioms from the book are rederived from the interior-left
rule and pinned by construction tests, never transcribed. The normative
derivations live in `crates/topo/src/entity.rs`.

**Face orientation sense.** A face carries `Face::sense: bool`: `true`
iff the face's material side agrees with its surface's chart normal, so
the outward normal at a point is `n(u, v)` where `sense` is `true` and
`−n(u, v)` where it is `false`. The analytic
chart normals admit no reversal by reparameterization (cylinder, cone
and torus normals are odd in the radius; the sphere's is even and
outward under the `radius > 0` convention — a negative-radius sphere is
rejected as a representation), so the bit on the face is the
representation of reversal. Normative consequences:
- The interior-left rule is stated against the sense-signed chart
  normal.
- Orientation reversal is **exact structure**, never a numeric decide:
  `revert` flips `sense` on every face carried by a non-plane surface,
  negates the stored normal of `Plane`-carried faces, and inverts every
  joint element, moving it onto its source predecessor (a joint's
  element read from the other side is its inverse — `topo`'s
  `JointElement`); no loop's anchor moves. The two normal encodings are
  exclusive by surface kind, so every outward normal is negated exactly
  once, inverting an element is exact integer arithmetic, and
  `revert ∘ revert` is bit-identical at every scalar backend.
- A face's `sense` is decided where its chart is decided. An Euler
  operator minting a face on its parent's chart (`same_chart`: one
  key, or keys sharing one payload) derives the bit from its own
  topology: a `mef` fragment is a piece of the parent's region and
  takes the parent's bit; the ring `mfkrh` promotes was wound
  clockwise about the parent's outward normal and now bounds its face
  counter-clockwise, so that face takes the parent's bit negated
  (`kfmrh` demotes the other way). A face minted or re-charted onto
  any other chart carries the bit its caller states beside the
  surface (`FaceSurface::New`, `Shared`); a stated bit that
  contradicts the derived one on the parent's chart is refused, typed,
  before mutating. Never a numeric compare, and never a default. Where
  the parent bounds no region yet, its bit and so the derived one are
  provisional, and the constructor states the honest bit when it
  charts the face.
- Every "which way is out" consumer (tier gates, mass-properties flux,
  boolean classification, tessellation and export winding) reads the
  signed normal, or documents in place why it is sense-invariant.
- The bit is exactly STEP's `advanced_face.same_sense`, so the exporter
  consumes it rather than deriving it. Bodies are not serialized ([determinism]),
  so persistence is unaffected.

**The operator set.** `[topology.operators]`
Ten operators in five make/kill pairs —
`mvfs`/`kvfs`, `mev`/`kev`, `mef`/`kef`, `kemr`/`mekr`, `kfmrh`/`mfkrh`
— plus the `ring_move` reparenting helper, deliberately **not** an
Euler operator (`mef` does not reclassify rings, after GWB's `ringmv`).
Addressing is by half-edge key plus per-op **site enums** whose
variants are the degenerate cases (`MevSite::{Fan, Lone}`): degenerate
sites live in the argument types, not behind null checks. GWB's id-scan
layer is dropped; arena keys are the stable O(1) handles. The uniform
per-op contract: **atomic** (typed-error preconditions fully resolve
before an infallible mutation phase; a failed op consumes no key
slots), **deterministic minting order** (documented per op — [determinism]
lineage replay), and a **debug-asserted postcondition** — the declared
arena delta at every call, the whole-body tier-1 re-derivation once per
public door ([topology]).
Association convention: **the given/first half-edge's side is the new
or affected thing** — `mef`'s `he1` side becomes the new face's outer
loop, `kemr`'s `he1` side becomes the ring, `kef` kills the given
half-edge's face, `kev` the vertex it points at. Cross-shell `kfmrh` is
the shell-fusion form (same solid), `mfkrh` its inverse; `ring_move`
reparents only within one shell (`EulerOpError::CrossShell`).

**Validity tiers.** `[topology.tiers]`

1. **Tier 1 "euler-valid"** — the structural invariant of every
   Euler-reachable state, construction scaffolding included (empty
   loops, struts, self-loop edges, laminae are mandatory
   intermediates); what each operator debug-asserts. The checklist:
   referential integrity across all arenas (orphan geometry is an
   error); half-edge chain coherence; mate involution/antiparallelism;
   vertex anchoring (every vertex is referenced by ≥ 1 half-edge XOR is
   the lone vertex of exactly one Empty loop); vertex-orbit closure
   (manifoldness — watertightness is structural in the half-edge
   form); the ownership/back-pointer partition; shell-partition/
   edge-adjacency coherence; arity floors; bidirectional [identity] provenance.
   The checklist guarantees, and no check of its own repeats, the
   **component-aware per-shell Euler–Poincaré**: per connected
   component of a shell's incidence complex, v − e + f − r = 2(1 − g)
   with g a non-negative integer, summing per shell to 2(c − Σgᵢ) over
   its c components — each component is a closed, connected,
   orientable surface by the checks above. The validator counts each
   shell's components (for tier 2's c = 1) with its own walk, apart from
   the operators' shared one. The naive per-body form is wrong for tier-1
   bodies — `mfkrh` on a detached ring disconnects a shell's surface
   while a single shell entity remains.
2. **Tier 2 "closed solid"** (`validate_closed`) — tier 1 plus: no
   empty loops, no valence-1 vertices but a wrap edge's tip (any valence-1
   end of a wrap edge, read off the stored wrap flag; both ends of a lone
   wrap edge are tips), and c = 1 per shell (the third
   ban is independent: a promoted detached cycle ring disconnects a
   shell with neither an empty loop nor a strut).
3. **Tier 3 "geometric"** — [tolerance.residuals] residual certification, plus the
   **material wedge-angle predicate**: at every edge the two faces'
   tangent planes either part, a **crease**, or are one plane, a
   **tangency**. They part only where no move within the band takes the
   edge off either face or turns their surfaces tangent beside it.
   Today's means: the greatest parting the first two orders give
   across the edge over the narrower face's run R from it,
   max over 0 ≤ s ≤ R of (sin θ·s − ½|κ_rel|·s²), held against the
   band, with θ the angle between the tangent planes and κ_rel the
   surfaces' relative normal curvature across the edge, unsigned; a
   crease reads it from below and a tangency from above. At a crease
   the material wedge ∈ (0, 2π); at a tangency wedge = π is the
   legal smooth-seam case; and the ends carry a **second-order arm**:
   wedge = 0 (a cusp) and wedge = 2π (a knife slit, an isolated cusp's
   `revert` image — legal together or not at all) are legal iff the tangency is
   **jet-determinate**: quadratic transverse separation with κ_rel
   bounded away from zero — `TangentIntersection`'s own margin, so the
   cusp edge's honest description IS `TangentIntersection` wherever the
   tangent certificate's lane reaches. The ends are derived from the
   body exactly as the π seam is: a cusp and a smooth seam are the same
   tangent junction on one shared edge, told apart only by the sign of
   the two faces' outward normals, which the body already certifies.
   The shared edge is the structural record. A tangency is constructed
   (the profile's cusp joint, a tangency construction, [coincidence]) or decided
   Zero by its margin where an op meets it, and a tangency decided from
   values is recorded and checked by the `unproven-coincidence` lint
   like any coincidence. In-band κ_rel escalates; osculation
   refuses (`LaminaWedge`). The
   arm admits no laminae, so zero-volume bodies stay geometric defects.
   Where more than two sheets meet on a line, the material decides the
   edges, as the manifold boundary of the material rather than of its
   surface: each creased material sector between two consecutive
   sheets is one edge, bounding that wedge alone; a sector of exactly π
   is a face continuing, with no edge there; and the material sectors
   on one line are disjoint, so no face passes through an edge's
   material wedge. So a doubled cusp (two material wedges on one
   tangent line) and a reflex edge lying in one of its own faces are
   two coincident distinct edges, each classifying separately; an edge
   touching a face from outside its wedge stays one edge, in contact
   with that face. Where four sheets continue through a piece of a
   tangent locus (C7: a stretch along which κ_rel keeps one definite
   sign) and the crescents beside it are material, each cusp is a
   creased sector of wedge 0, so the piece carries two coincident cusp
   edges, one per cusp, each classifying separately; a cusp edge ends at
   a neutral point only as a vertex where the crossing branch meets it,
   and over its open span κ_rel stays bounded away from zero; where the crescents are
   void, the wedges are a touch between faces, recorded like any touch,
   and no op cuts edges to make a junction of it. Where the locus ends
   inside a face, that face carries its edges as a zero-area ring,
   which bounds no hole and whose winding is exempt; where it reaches
   the face's boundary, as a slit of that loop; where it closes inside
   a face (a circle), it cuts the face in two along it, with no ring
   and no slit. The complement pairs
   the sheets differently, so a door that complements material across
   such a locus re-pairs there.
   Tier 3′ reads every touch for sides, the coincident edges on one
   piece included. Along a piece, touching cells' materials lie on
   opposite sides of each other (each material sector has its own
   edge). At an isolated point where one solid touches itself, no
   crease runs through the touch, and the solid's whole link there
   (every face of the solid through the point) bounds one material:
   no two sheets cross, and each region about the point reads one
   sense from every face bordering it (its winding over the sphere of
   directions takes two consecutive values). A region two solids'
   materials share is interference (C6); one solid's own material
   shared across a point touch is legal (C4).
   Consumers with no wedge-0/2π answer (fillet, offset, mesh sizing,
   sector classification), and none for a body's curve-touch records,
   refuse typed at the consumer.
   Also at tier 3: **maximal edges** (a joinable vertex at rest is a
   construction that stopped half-way, `JoinableVertexAtRest`; a
   vertex whose regularity reading lands in the sliver band, so that
   whether it is joinable is undecided, refuses too, with the
   tighten-the-tolerance recourse: a size the run's ε cannot tell from
   a pole or apex), **maximal faces** (exactly what `merge_coplanar_faces` leaves: two
   faces either side of an edge that the merge would glue are
   `MergeableFacesAtRest`, and a pair it cannot read is
   `MergeUndecidedAtRest`; a curved wall's period cut and a curved run
   the merge records as skipped stand, and a spline record is never
   decided equal to another by value),
   **chart singularities as vertices** (every sphere
   pole and cone apex in a face's closure is a vertex of it, placed on
   the boundary by `geom_brep::chart_singularity::place_on_boundary`,
   the reading STEP import normalizes by, and in the interior by the
   face's point-in-face door; one in the interior or inside an edge is
   `ChartSingularityNotAVertex`, and one whose distance to the boundary
   is in band, or whose side the door reads in band, is
   `ChartSingularityUndecided`; and every wrap
   edge's tip lies on its face's chart singularity, read at the joint
   between the edge's two halves by the incidence the loop walk takes
   the face's turn at that joint by, `WrapTipOffChartSingularity`,
   `WrapTipWithoutChartSingularity` on a surface with no singular point,
   or `WrapTipUndecided`, whose ending passes zero alone;
   a vertex's incidence on a singular point is one reading,
   `geom_brep::chart_singularity::vertex_at_singular_point`, which the
   at-vertex placement, the joint decision and the tip rule all read),
   **one region per face** off the plane (each surface cycle on the
   face's side of every other, read by the point-in-face doors cut to
   one cycle, a torus's essential cycles as one pair:
   `CycleOffFaceSide`, `CycleSideUndecided`, `EssentialCyclesUnpaired`;
   `src/one_region.rs`; an empty surface boundary on a closed surface is
   signed by the face's sense, and a chart-free reader takes the wrap
   tip's vertex as its datum of the face's side),
   **prefer-intrinsic
   enforcement** ([edges]) and the
   **orientation invariant** (a solid's shells leave infinity outside
   it: a certified negative volume is inside out ⇒ invalid whatever a
   ray reads; then every shell's role is read, one shell at a time, by
   the reader of a shell's role, [coincidence.booleans] — a ray aimed
   from outside the shell at one of its faces, the certified signed
   volume where no ray reads — a solid's only shell included; no
   `Outer` among them ⇒ inside out, more than one ⇒ two outer shells,
   else the voids' nesting is check 10's; a shell whose role no reading
   decides refuses — an orientation probe, not a thinness gate, at every
   door). A solid's or a body's side at infinity is never read off its
   faces as one selection: it follows from its shells' roles, and a
   selection of several shells carries the side it was built with (a
   finished body's is `Out`, its complement's `In`). A shell's role is
   read behind the embedding check below and behind the sense gate,
   which holds each face's sense bit against the side its loops'
   traversal encodes, wherever that side reads (a face whose side does
   not read is exempt there). On an embedded shell whose faces all agree
   so, every aimed ray reads one side; a shell that crosses itself has
   no side to read. Laminae live here, not at
   tier 2: two faces glued along their whole shared boundary is a
   two-hemisphere ball's incidence structure, so a zero-volume lamina
   is a geometric defect, not a topological one. Global
   self-intersection / minimum clearance is the interval clearance
   engine's: its body-level half — cell subdivision over a `Body<T>`
   at any certifying scalar, in interval arithmetic — is
   `topo::clearance` (ruled at #1737), with the parameter-box outer
   half above it in `editor-core`, so a verb that must certify a
   boundary embedded (`shell`'s cavity clone) can run the same engine
   at a certifying scalar and refuse typed at the door.

   A **finished body** (`AtRestBody`) is a body together with its own
   contact records, and passes tier 3′ against them: none, for a body
   that touches nothing, where the census must find no coincidence at
   all. Its records travel inside it, never beside it. Every door that
   consumes a finished body has its operand's records by construction,
   carries them through its own lineage, adds the records of the
   coincidences it decided itself, and pays the gate on each finished
   body it returns, once, at the door that built it. Two edges an op
   decides lie on one locus (a slit's two copies, a ring's) are two
   cells, each with its own face pair's description ([edges]), so the
   op records them, straight or curved alike, citing its decision; the
   census confirms the record, by reconstruction from its bounds for a
   straight pair, and infers no record from shared bounds.
   **Where the code stands against that today.** A finished body
   holds no record its gate read and did not confirm: the gate reads
   each record it is handed where it lies, and one the census read and
   did not confirm (stale, contradicted, in the band, undecided)
   refuses at the door that handed it over. A record backs a meeting
   and never its sides, so where the gate confirms an edge–edge record
   of two edges overlapping along one line or one curve it reads their
   two material wedges as tier 3′ does, and refuses them overlapping or
   unread; a record of two edges crossing at a point is read for the
   meeting alone. Two edges tier 3 finds leaving a vertex along one
   line or one curve are a coincidence it hands to the gate, which
   refuses the pair `UnrecordedContact` where no edge–edge record of it
   is handed over, and otherwise reads its sides as it confirms the
   record. A record no census lane
   can read (the lane says so where it declines:
   `ContactReach::NoLane`) is held on its citation only where no
   reading decides its two cells apart. The tangent locus reads a face
   pair's carriers over the two faces' meet (what their covers share):
   a plane and a cylinder, or two cylinders, along a line where they are
   tangent within the band there, a plane across a cylinder's
   axis tangent to it nowhere, and two cylinders on skew axes as a point
   touch; an edge lying on a face's carrier is read outside the face
   where no edge of its boundary meets it. The body names the bar it paid (`AtRestBody::bar`): tier 3′ over its records where the
   census confirmed every one and, at a `⊔`, left no finding between
   its arrivals; tier 3 where one waits on a lane or the body holds
   none. `finish` takes the body with its records (`Built`); a
   `⊔`'s gate (`finish_assembled`) takes its arrivals, reads the
   records off them, runs the census as the deciding operation between
   them and holds what it records. That is short of the sentence above
   in two respects, each with the rows that owe it. A record held on
   its citation is held unread: an edge lying in a face's carrier
   inside it (a curve touch along the edge's own carrier), two carriers
   outside the locus and point lanes (a sphere against a cylinder off
   its axis, a cone, a torus off its coaxial circle), a kind outside the
   rest inventory or the jet certificate's lane, a trim the containment
   door does not read and a curve × face arm not built; and a false one
   of such a kind, whose cells no separating direction parts, is held
   too
   (`work/heldrecords/a-recorded-tangency-past-the-certifiers-set-is-held-on-its-citation.md`,
   with the test that demonstrates it): each kind owes the census a
   lane.
   And no gate yet searches a body for a meeting its records do not
   state, so a body handed no record is finished at tier 3 and no
   census reads it: the search waits on lanes the census does not have
   for shapes the doors build (two curved solids within reach,
   `work/reachhold/boolean-door-runs-the-census-over-its-result.md`;
   the split's own touches and curved counts,
   `work/heldrecords/the-splits-at-rest-gate-reads-tier-3-where-a-finished-body-owes-tier-3-prime.md`),
   and
   `work/heldrecords/the-gate-raises-no-unbacked-meeting-until-the-census-reads-what-doors-build.md`
   owes it.
   Construction state (tier 1, or tier 2 without geometric
   certification) is what Euler operators hand back, and becomes a
   finished body only through the at-rest gate.
4. **Tier 3′ "pseudomanifold"** (`validate_pseudomanifold`) — the
   honest at-rest tier for boolean results that *touch*: contacts
   limited to entirely-coincident-but-distinct edges, edge-on-face,
   vertex-on-face, vertex-on-edge/vertex — touching allowed, proper
   self-intersection not. Composition: tier 3's local battery
   verbatim (shared extraction) plus a **global coincidence census**
   plus **two-directional contact-record certification**:
   - The census is exact on the planar inventory and admits every
     carrier kind: same-key opposed-sense curved pairs certify through
     the conformal arm, face–face records through the patch
     certifier on one carrier or two planes and the jet schedule
     along the closed-form tangent line on two other carriers,
     cross-solid pairs with a curved
     side in reach refuse as undecidable, and within one solid the
     census reads only the pairs a record names, the embedding
     question searching the rest (DESIGN `[topology.tiers]`). A record or candidate outside a certifier's lane refuses
     typed `CensusUnsupported`, never samples. Every comparison is a
     named trilean ([verdicts]); indeterminates surface as typed
     `CensusEscalated`, never a silent skip.
   - A census finding decides one number per pair of cells (two edges,
     an edge and a face, a vertex and a face, two faces), read between
     the cells themselves, never between the infinite lines or planes
     they lie on, and signed where a face gives a side. For cells that
     share nothing it is their minimum distance. Cells that share a
     vertex, a point key or an edge meet there by construction, and the
     question is whether they meet anywhere else: the number is their
     largest distance over the shorter cell, beyond what they share. For
     straight cells it falls at the shorter cell's far end, its length
     times the sine of the angle between them ([tolerance.epsilon]'s d = r·θ, with
     the cell's own extent as the arm). The verdict's three arms ([verdicts]) read it: a
     definite number is a legal configuration, however thin; one in the
     sliver band refuses; a Zero is a coincidence (the cells are one
     over their extent), which the op that made the body glues and
     records ([coincidence]), so a census Zero no record backs is that op's
     defect. Near what two cells share, every pair is within the band
     whatever its angle. That neighbourhood is not a coincidence, and
     its extent is not a number the census reads.
     A pair's number is read over the extent its verdict is used over
     (`crates/geom-core/README.md`, the consumed extent). A touch is
     used only on its locus, so a face–face tangency is read over the
     two faces' meet (the region both can occupy), at the door that
     records it and at rest alike. Its second order is the faces' parting
     where they run beside each other off the locus, so it is levered at
     how far both run off it: on each side of the locus, the lesser of
     the two faces' runs across it in the plane they share there, and
     the greater of the two sides. That run is a margin like any other:
     two faces whose run is Zero meet only on the locus, have no second
     order to read, and hold their tangency on the first-order readings
     alone; a run in the sliver band refuses; a definite run levers the
     second order. A reading of one direction off the locus is levered at
     how far both faces run that way; a face pair that does not both run
     there does not decide it. Two faces that hold no length of the locus
     in common do not touch along it; they touch at a point, and each
     direction off it is levered at how far both faces run that way. A
     run that cannot be read across the locus is not
     certifiable, and no wider extent stands in for it. A coincidence makes the two cells
     one over all of both, so it is read over their union.
   - Certification runs **both directions and never scans-to-bless in
     either**: a census finding with no backing record is never silently
     blessed ((iii) below); a record with no geometric witness is stale
     and refuses typed. Structural sharing (same surface, or two
     vertices on one point key) needs no record; two edges between the
     same two point keys are owed their edge–edge record, since the
     census infers no record from shared bounds. Vertices an op knows or
     decides to be one point share one point key, whether they stay in
     one solid or lie in two: an op that cuts one vertex into copies
     hands each copy the original's point, as it hands a cut face's
     fragments one surface; vertices whose gap an op decided Zero share
     the key of the point it keeps (between a boolean's two operands,
     the glue's kept side's, [coincidence.booleans]), and the op records
     that decision (a `VertexFusion` row, cited by the pair's
     vertex-vertex record) for the lint, not for the census. A Zero-gap
     vertex pair on two point keys in a finished body is its producer's
     defect.
   - A contact record is a pair of cells, one from each touching
     shell (or each side of a shell's pinch, whose two sides touch
     within one shell, recorded as between shells), whose interiors meet, plus its backing: a
     coincidence an op decided Zero, recorded ([coincidence]). The record is
     that pair and nothing else: an unordered pair of the body's own
     cells, in canonical order, in one list a citation addresses by
     position. It carries no operand label, no stored granularity and
     no witness. Its kind (vertex–vertex, vertex–edge, vertex–face,
     edge–edge, edge–face, face–face) is the two cells' dimensions, and
     whether it touches at a point, along a curve or over a patch is
     read from the two cells' geometry by the census (CONTACT-DESIGN
     C3), whose rungs back a subordinate vertex event. An operation's
     own working vocabulary (the boolean's operand-tagged cells) stays
     inside it and is dropped at its carry. Every pair whose interiors
     meet is recorded, an edge lying in a face or along an edge
     included; only how the census confirms a record depends on its
     geometry. A straight edge in a plane, or two collinear lines, is
     confirmed by reconstruction from its bounding vertex records
     (between two backed bounds, two lines sharing two points are one
     line; a missing bounding record is an unbacked contact, never
     inferred), a curved one as a curve touch; a crossing of two edge
     interiors has no bound, and its edge-edge record backs it. Every op carries the records through
     one lineage, which states for each cell what the op made of it:
     held whole, by each of the cells it names, every one holding its
     interior: the cell itself, its copies, or a cell that took it in (a
     merge's face, a join's edge, a seam); divided, into its pieces and
     the cells the op minted between them, and the cells it removed,
     each named; or removed whole. A cut copies each cell lying on it
     once per run of material it bounds there (a vertex on the plane, or
     an edge lying in it, copied onto each side whose material reaches
     it, and twice onto a side whose material lies on both sides of it),
     and states each copy where it mints it; the cell is held by each
     copy. One carry, for the boolean and
     every surgery verb alike, lands a record whose two cells the op held
     on their images by lineage, unread, each image on
     its cell's carrier and holding its old interior and the record read
     where it was minted; it puts each pair drawn from a divided cell's
     images, or from an image that does not hold its cell's geometry (a
     cell an offset or blend moved under its key), to the census's
     record confirm, and the record lands on every such pair whose
     interiors meet, each landing citing it. Two
     cells an op minted on a record's two cells and that meet at a point
     meet where the record puts them when one cut made both, as the
     split's one plane does, and the landing cites the record alone; an
     op that cuts with many surfaces (the boolean's tool) decides every
     such meeting at its door ([coincidence]), and the landing cites the decision
     beside the record; any other op refuses one. A record
     that lands on no kept pair is read the same way against the
     cells the op removed, and is consumed where it lands only on
     them, or where the op put its two cells in different
     result bodies, each holding images of one cell alone and each
     reaching the cut by a decision the op made: the touch is
     then a meeting between two bodies, as a split's two sides meet
     across its plane, which no body's records state. It is stale
     otherwise; a cell the lineage does not cover
     refuses. A cell that replaces another without holding its interior
     (a blend face for the edge it rounds) takes no record from it.
   - **Certification strength equals its skeleton**: a curve touch is
     certified at its jet samples plus hull bounds, a patch by
     definitely-positive region overlap in the shared chart, and a
     planar area contact between two solids is that patch, one face
     pair, whatever records its corners and segments carry.
     Nested-shell pure containment (a void, zero coincidences) is
     census-invisible and certifies — the voids story below, not a
     gap.

   **Touching is always recorded**: (i) operand coincidences are
   decided by margined verdicts ([coincidence]) — a Zero margin is a coincidence,
   and a sliver-band one is an escalated typed error, never contact;
   (ii) result-side touching arises only from those coincidences
   propagated through the op's lineage, from the op's own decision
   where two cells it minted on one meet at a point, or from an op's
   copies of one vertex at such a coincidence, which share its point; the result carries
   machine-checkable contact records (the ON-set survivors, carried
   across seam-zip/merge mints by a descendant map, never re-derived),
   each citing the coincidence ([coincidence]) that backs it, which the
   `unproven-coincidence` lint checks; (iii) a contact the
   census discovers that no record backs is never silently blessed:
   between copies at rest it is an `unproven-coincidence` finding
   ([coincidence]), and inside one op's result it is that op's defect, refused
   typed.

   **Validity class rides the result wrapper, never a mutable `Body`
   field**: a boolean result is `BooleanBody` — body + contacts — whose
   at-rest gate is `validate_pseudomanifold(&body, &contacts)` over its
   own contact list, empty or not; with the list empty, the census must
   find nothing.

   **Representability boundary**: pseudomanifold touching via
   *distinct* entities (two vertices at one point, two edges on one
   segment) is representable in the half-edge structure and is a typed
   *success* carrying its 3′ records. A single edge with >2 faces, or a
   wedge fan sharing one entity, assembles faces into something that is
   not a solid; the half-edge structure does not represent it.

**Structural conventions.**

- **Sweeps emit single-shell primary boundaries; every CAVITY is born
  through the shared void-insertion door.** A cavity's boundary is a
  disconnected interior shell, and its bookkeeping — orientation,
  census participation, containment evidence — has exactly one home:
  `topo::insert_void`, the door the boolean owns, callable without the
  SSI pipeline for provably-no-crossing cases with caller-certified
  containment. Four producers: boolean subtraction (its probe
  verdicts); `shell`'s sealed hollow (its offset margin, OFFSET-DESIGN
  O4); the full revolve of a profile, DEFINED as
  `revolve(filled) − Σ revolve(pocket)`, where its pockets are its hole
  loops and the region each gap between two of its axis runs closes, and
  `filled` is the profile with its pockets added (one axis run, from the
  lowest run's lower end to the highest run's upper end), executed through
  the degenerate no-crossing arm (the profile's validated 2-D margins); and
  a concave blend's fill sealing a blind hole's mouth, DEFINED by the
  blend's Boolean semantics (`S ∪ F`) and executed by its surgery (the
  mouth's cycle on the face the fill covers).
  Recipe-layer sugar may wrap any of these; the door stays the one
  birthplace. A revolve reads an arc by its interior: an arc whose
  interior crosses the axis refuses, and otherwise the signed distance
  of its circle's centre from the axis picks the [surfaces] kind — zero,
  a sphere; more than the minor radius, a ring torus; otherwise one
  sheet of a spindle or horn torus, whose points on the axis are apex
  vertices in the pole form.
- **∅, disjoint, and voids are typed results.** ∅ is a typed success
  value (`BooleanResult::Empty`), not an error. **A solid is one piece
  of material**: the `Outer` shell around it and the `Void` shells of
  the cavities in its material, which together bound that material and
  nothing else. A cavity belongs to the piece whose material surrounds
  it, so an island inside a cavity is a solid of its own, and a cavity
  inside that island is the island's. Pieces that only touch (at a
  corner, along an edge, or across a face that contact records hold
  apart) are distinct solids, because touching is between distinct
  entities (tier 3′). A piece that touches itself stays one solid,
  over an area too: `(bolt ⊔ plate) ∪ bead` is one connected solid
  whose bolt and plate faces lie on each other, held apart by a record
  that cites the `⊔` that decided it. Until the census and tier 3′
  read an area self-touch inside one shell, an operator whose result
  holds one refuses typed, naming the pair. A
  body is any number of solids, so a disjoint union is a body of
  several solids. Booleans, `shell` and `split` take bodies and return
  bodies, and each sorts its result into solids, so every output is an
  operand, a body `⊔` assembled among them: an operator above it
  decides only the meetings between its own operands (DESIGN
  [coincidence.booleans]). Which solids are one part stays recipe
  structure, never body state (`crates/editor-core/ASSEMBLY.md`, A2).
  The extrude/full-revolve
  hole asymmetry is structural: extruded holes are cap-to-cap tunnels
  (one shell, genus); full-revolve holes are cavities (a second shell,
  through the door); partial revolve is extrude-shaped and carries
  holes in its one shell.
- **Coincidence discipline in the reduction.** Every
  reduction/classification comparison is a trilean ([verdicts]): definitely-off
  ⇒ clean side, decided Zero ⇒ ON, in-band ⇒ escalated typed error (a
  genuine sliver: the operand pair is ill-conditioned at this ε). An
  ON verdict that only places topology is derived; one that would make
  pieces of one result touch (a split vertex whose orbit has two or
  more runs on one side) is a coincidence decided from values, built,
  recorded and reported by the `unproven-coincidence` lint unless it is
  structural ([coincidence]). No snapping beyond the Zero verdict: a merged face
  keeps one operand's description, and nothing in the sliver band is
  moved. Booleans on independently modeled nearly-touching bodies fail
  loudly rather than guess — the design thesis; the resolution is one
  construction or an explicit [import]-style repair/adoption op.
- **Maximal-faces precondition and the merge stage.** Booleans
  precondition no two adjacent coplanar faces (`NonMaximalFaces`); the
  explicit opt-in normalization op is `merge_coplanar_faces` (merging
  is never silent), and boolean *outputs* run it as a documented final
  stage of the op's contract — the seam zip manufactures coplanar
  pairs by construction; the recipe records one boolean node, not
  hidden healing. A sweep mints no same-key adjacency to merge: it
  builds one wall per run of profile pieces on one carrier
  (`crates/sweep/README.md`, "Walls"). Merge glues on a Zero verdict
  between the carriers ([coincidence]), never on bit-equality: a boolean merges a
  cross-operand coplanar pair its margins decide a continuation, records
  it for the `unproven-coincidence` lint, and keeps one description. A boolean whose output
  stage cannot glue a planar group its verdicts decided a continuation refuses
  the step with the merge's own typed reason, so every boolean output
  is a legal boolean operand; only a curved group's skip is recorded
  and shipped. Every op's output also has **maximal edges**: no
  *joinable* vertex, meaning valence 2 with two distinct edges on one
  structural carrier between the same two faces, or both a wrap edge of
  one face: a station on its seam, which the face's loop passes twice
  and the join's kill takes at both passes. Two edges are on one
  structural carrier when both lie on one locus of the faces' surface
  pair, or on one iso family of one surface's chart, and that locus is
  one regular curve at their shared vertex: the surfaces are transverse
  there (tangent arms one order up), or the chart is regular there.
  Distinct components of one locus never share a point, so on these
  arms the vertex decides the branch, and nothing is compared between
  the two edges. Where the pair under-determines the locus (an
  `OnPair` edge, beside another or beside a tangency piece of the same
  seam), the locus is the edge's carrier, and the two edges are
  compared: they are one where each lies on the other's carrier run on
  through the vertex, by structure where they are pieces of one stated
  carrier, else read at each one's stations, so the answer does not
  hang on which edge the join keeps. The joined edge of a smooth pair
  stores what the must-carry rule reads over its span. The iso-family
  arm and the carrier reading each read a carrier, so a boolean whose
  join makes two of its input edges one on either records that
  reading's Zero, the largest its class gates decided on the family or
  the most a carrier misses the other carrier by, as one coincidence
  row naming the two (`DecisionSite::CarrierJoin`, one carrier
  continuing) for the `unproven-coincidence` lint ([coincidence]); a
  join of two pieces of one input edge is that edge read twice, and a
  join of two edges whose descriptions name one surface pair that
  determines their locus is that pair's locus read twice, so neither
  records anything. A pole, a
  cone's apex or any point where the locus is not one curve is never
  joinable; a reading of the vertex in the margin band refuses
  typed. A closed edge the join makes keeps one *conventional vertex*:
  a vertex whose only edge is that one closed edge, at both its ends.
  Its position, and the edge's parameter origin and witness that hang
  on it, are conventional data the kernel owns, like a seam's place.
  The vertex has no identity of its own. It mints no name a reference
  binds to; a reference or a pick there resolves to the edge, and a
  record, census reading or later cut at its point reads the edge's
  interior. A sweep builds one rim
  edge per run, as it builds one wall, and a boolean's output stage joins
  every joinable vertex after the merge, whatever drew it. A body is then
  the unique complex with maximal faces and maximal edges over its face
  partition, up to the position of each closed edge's conventional
  vertex, so a union's member order decides only which description a
  glued face keeps and which fold step a refusal names (DESIGN
  [operations.operators]), and the form is checked at rest on the
  result alone, with no history, by
  the one predicate the join takes a vertex by, and the one test the
  merge takes a face pair by: every door that can leave such a pair,
  import and the half revolve included, ends with the merge, and
  every door that finishes a body ends with the join, and a vertex
  whose regularity reading lands in the sliver band refuses at rest,
  naming the tolerance below which it would be decided.
  Load-bearing dependency: `merge_coplanar_faces` **never fuses two
  vertices into one**. A contact record is a pair of cells, one from each
  touching shell (or two of one shell, where a piece touches itself;
  vertex, edge or face), whose interiors meet, plus its
  backing. A vertex resting on an edge's interior is the record
  (vertex, edge). The output stage deletes a vertex in two shapes, both
  recorded in `killed_vertices`:
  - the free end of a seam edge the glue left dangling inside the
    merged face, which goes together with its edge;
  - a joinable vertex, whose two edges become one.

  The join carries every record citing the three cells it replaces to
  the edge it makes, by substitution with its backing unchanged, so
  records are written by the op that changes their entities and never
  re-derived at the gate (F1). Tier 3′'s strict record-drop rule (a
  contact record whose vertex pair fused into one vertex is consumed and
  drops) is correct *because* nothing is fused. Any future fusing
  re-opens the record-carriage class.

**C4 — A glued pair reads its record.** An operation glues a cross-operand
face pair at its glue door (`boolean::glue`) on a margin decided Zero
over its two faces and every face its census moves
(`[topo.one-record.boolean]`), under the class its senses make it (`GlueClass`:
`Rest` one carrier opposed, a continuation one carrier aligned), or on
the witness lane's tangency along a locus (`Tangent`). The declaration
door records the decision once (`crate::coincidence`), as the glue door
decided it (`boolean::Glued`): a one-carrier pair on the margin it was
decided one on, a tangency on what the witness lane certified along its
locus. The pair's class is
its record (`GlueClass::relation`): every consuming site — the corner
sites (`recl`, `vtxfac`) and a fold step — reads the glued relation
from it and measures the pair nowhere again (`[coincidence.booleans]`),
and a one-carrier pair's faces are left on one surface record by the
result's merge, which reads the class the pair lies in with its runs
(`[topo.one-record.boolean]`).
A corner reads only a glued pair as one surface; an unglued pair that
reaches its coplanar branch refuses on the corner's own reading: two
plane faces read parallel at a vertex pair's arm
(`boolean::fan::meeting`), their sectors overlapping, on that tilt
(`boolean::fan::unglued_parallel`, from the pair search,
`Coincidence(CornerCrossing)`; sectors that only touch there are no
record), and a corner
lying on a plane face by its bounds, on the reading that put it there,
carried from where it was read: a flank's or a line cone's
representative's own tie, or the steeper of a flat sector's two ties
(`boolean::unglued_corner`, `Coincidence(CornerBound)`).

At rest a record is read as the glue door reads a pair: nothing is
bridged. Each class states the facts that must verify DEFINITE and the
rulings that rule it out. Its door returns a verdict (`RestVerdict`,
`TangentVerdict`): the class on its margin, a ruling (`RestRuling`,
`TangentRuling`) on its closed row with the reading that decided it, or
a reading in band, which escalates (`ContactRefusal::{Escalated,
NotCertifiable}`). Only a record is contradicted: a ruling against one
is `ValidationError::ContactContradicted { record, verdict }`, a defect
of what wrote the record or its geometry. A pair the census discovers
with no record contradicts nothing. Where the line shows it apart or
crossing it is no touch; where it touches with its sides wrong the
defect is the body's: a crescent both materials hold
(`CuspEdgesMissing`), or outward normals that agree, or agree at one
tangent sample and oppose at another, the solid's material on both
sides of a face (`MaterialOnBothSides`).

- *`Rest`.* Must verify: one carrier through the face-pair door
  (`geom_brep::carrier_eq::INVENTORY`), each datum and the pair's displacement over
  the consumed extent — position data at a pivot, plus the angular data
  levered from it to the extent's far reach, plus the radius differences
  — decided Zero; senses opposed as an exact bit; overlap definitely
  positive on C3's chart authority. Ruled out by two carriers
  (`TwoCarriers`, on the datum decided apart where one was), by aligned
  senses (`SensesAligned`), or by definite separation on the patch.
  Escalated between.
- *`Tangent`.* Must verify: the two surfaces' separation along the
  shared normal within ε at every sample (the touch), first-order
  tangency along the witnessed locus, the witness within ε of each
  surface (C7's jet readings), and a definite second-order κ_rel.
  Definite separation and definite crossing are read on the separation;
  a witness off a surface is a bad witness, not a gap. Ruled out
  (`TangentRow`) by definite normal independence, definite crossing (as
  far as the sampled κ_rel sees it, C1), definite separation, a witness
  off a surface, and, for a contact, aligned senses or a crescent both
  materials hold. Two samples read tangent whose outward normals agree
  at one and oppose at the other are a definite crossing between them
  (`TangentRuling::SidesMixed`). The senses are read against the claim,
  and compared between samples, only once a sample is parallel, so a
  sample that is not tangent ends on perpendicular normals, its gap, its
  witness or its parallelism, never on agreeing or mixed senses. Along
  a line of curvature of
  both surfaces, which every ruling the lane reads and every latitude
  circle of two coaxial surfaces of revolution is, `n₁·n₂` is constant,
  so neither reaches it; a Villarceau circle two tori share can. An
  in-band κ_rel, or an exact zero at an isolated point, escalates.

- *`Junction`.* Two faces that both END on one circle. Must verify:
  the circle's identity (`rim_wedge::shared_rim`, decided Zero or
  refused in band); the routing's π wedge at every station round it
  (`rim_wedge::classify_shared_rim`, whose fold runs
  `second_order_walk` at each station, read through
  `geom_brep::rim_routing_wedge`: a station whose bend lands in the band
  leaves the seam's bend under-determined, not its wedge; the seam's
  description still refuses on it);
  the two faces leaving it on opposite sides (`rim_wedge::departures`);
  and each operand's own edges on the circle convex creases
  (`rim_wedge::rim_edges_convex`, `dihedral_sign` at each station of
  the edge's fold). No touch is claimed along the rim.

  A junction's interiors do not meet near the rim: each face leaves it
  along the other's backward direction, outside the other operand's
  material, which that operand's convex edge closes below π. So it
  owes no second-order margin: a straight tube leaving a bend G1, whose
  `κ_rel` passes through zero at two points of the rim, glues a
  junction. Anything short of the four reads (a concave rim edge, a
  departure on one side, a station the routing cannot decide) is no
  junction, and the door reads the rim as a tangency, as above. Every
  reader of a tangency answers a junction by its own arm: the sector
  lumps read its rim bound `On` and every other bound outside the other
  operand (`sectors::junction_lump`), and nothing descends to its second
  order.

  MATE-7's "osculating rims (in-band κ_rel) escalate" is the routing's
  in-band arm where the bend decides the wedge: faces facing each other
  part at a cusp or a slit by the sign of `κ_rel`, so a station whose
  bend lands in the band leaves that wedge undecided, no junction
  glues, and the table along the rim escalates as it always has. On a π
  seam the bend decides no wedge: the wedge is π, a first-order fact the
  normals decide at every station, and the material is smooth through
  the rim whatever the bend does there, a decided zero or one in band;
  only a tangency, whose interiors meet along the locus, needs the side
  the sheets part to.

The two doors are coupled: Door 2 receives the band Door 1's reading
leaves its premise (`glued_pair_overlap`'s `premise`) — the run's own
where Door 1 decided the carriers one, its zero edge halved where Door 1
read them in band (`in_band_premise`, the census's aligned in-band arm).
The planar interior-witness rung runs only on the run's own band (a point
on one carrier lies on the other only where the two are one), and the
cylinder enclosure's gates decide against the premise.

A boolean's face pairs are the glue its margins decide (`boolean::glue`),
or, at a fold step of the n-ary union or intersect (`nary_boolean`), the
verdicts that operation's own pairwise judgements decided over the
members it holds, read through the face lineage it advances from each
step's naming (`MemberLineage`), or, at a fold step of a cut's tool read
as its material, the meaning of the tool's own records
(`[topo.cut-material]`); no public input states a glue, so no glue goes
unrecorded by the judgement or the record that stated it. A fold step
reads a given pair's own record. No node declares a contact, a mate included
(`crates/editor-core/ASSEMBLY.md` A3). Bodies carry only verified records,
in the `BooleanBody` wrapper, never persisted. Replay is scalar-generic;
an indeterminate verification at an interval scalar aborts.

Failures, all typed: `UnrecordedContact` (the census);
`ContactContradicted` (a record at rest); `StaleContactDeclaration`; `CensusEscalated`. Invariant: a
pair is decided once, where it is glued, and every later read of it is
that decision.

**A cut reads its tool as material.** `[topo.cut-material]` A cut
whose tool's solids rest on each other, the face–face records between
them stating where, unites those solids before it cuts, and then runs
the ordinary cut: `t − (p ⊔ q)` is computed as `t − (p ∪ q)`
(`boolean::nary::cut_by_material`). A planar face–face record between
two solids is the union's given verdict, its meaning: a `⊔` records a
touch, the two materials on the two sides of where the faces meet, and
two planar faces a record holds apart lie on one plane, so the record
is one carrier with senses opposed, a `Rest` pair
(`contact::area_record`). The solids those verdicts join are folded,
one group at a time, each solid carved out of the tool with its keys
(`carve::solids_alone`), every step given the verdicts and judging no
pair of its own. A solid no verdict joins stands as it is, and the
material is each group's union beside the standing solids
(`boolean::material::assembled`). A record within one solid rides with
it, and one between two solids that stay apart rides on the material,
as a record of the `⊔` they stay. It is sound for three reasons:
- `−` removes its tool's material, and a `⊔`'s material is its pieces'
  ([operations.operators]), so the point set is the cut by the tool;
- each meeting's record is taken as the union's verdict and nothing is
  decided again, so the meeting is the tool's decision, carried
  ([coincidence.booleans]);
- nothing of the tool's fused meetings reaches the result, whose
  material is the cut part's, so a meeting inside an operand is never
  changed by an operator above it: the `⊔` value is not touched.

What a caller observes:
- **Refusals.**
  - A fold step's refusal is `BooleanError::ToolFuseRefused`, wrapping the union's own: a seat the union has no glue arm for refuses there, naming the carrier pair in the keys of the tool's carved solids.
  - A record the door cannot take refuses `ToolSeatUnread` naming it: a face–face record of curved faces between two solids, which may be an area or a line tangency; or a lower-cell record between two solids one group fuses, a meeting inside the solid they become that no verdict states.
  - A planar face–face record inside one solid is a solid touching itself over an area, `TouchesItself`.
  - A record key the tool does not hold is `InvalidInput`, as for any carried record.
  - A record the fold cannot carry onto the material is `ToolSeatUnread` naming it.
- **A face–face record the tool holds is taken at its word.** One between two planar faces of two solids is glued as `Rest`. One that is no touch fails loudly, where the union's class reading reads the glued faces' cells against the kept record (`ToolFuseRefused`, the union's `ClassUnheld`), and never builds.
- **Names.** The result names the tool's cells: every operand-B cell of the cut's naming, rows, holdings and records is read back through the union to the tool's (`boolean::material::Through`).
  - A face the union divided is a piece of the tool's face, and a merged face holds each face it holds.
  - An edge along which the union fused two solids is a seam between two of the tool's faces (`BooleanNaming::fused_seams`), as a union's is.
  - A row on a cell the union minted is stated as the meeting of the tool's cells it lies on: a vertex where two of the tool's edges cross, a seam between two faces.

The record keeps "the pair and nothing else" ([topology.records]): the class
is what a planar record means, not a stored or carried class.

### The embedding question

How DESIGN `[topology.tiers]`'s embedding question is proved: whether a
solid's boundary, or two solids' boundaries, meet only at their ties
(the places a body states it meets itself). It is asked inside the gate
once tier 3 has passed. It reads tier 3's facts from its verdict and
never decides one again over a cell. At every scalar it decides with the
band every verdict decides with, K·ε ([tolerance.recourse]).

**Pieces that do not meet.** Pieces of a solid's boundary, or of two
solids', that do not meet (no shared edge or vertex, and no tie) are
more than K·ε apart.

**Faces that meet, and a face read against itself.** Where faces do
meet, or a face is read against itself, the question reads from the
verdict what tier 3 decided there (an edge's class and turn, an end, a
tied vertex, a pole or apex vertex) and decides none of it. Beside what
two faces share they are within the band of each other whatever their
angle ([topology.census]), and so are the edges that meet there. So
there the question cannot ask for distance between what meets. It asks
what it asks of pieces that do not meet, as three distances:
- **A part off what they share.** Each part of either face's boundary
  that does not meet what they share (an edge with no vertex on it, a
  vertex off it) is more than the band from the other face.
- **An unshared edge that meets what they share.** Such an edge is
  within the band of the other face beside each of its ends on what they
  share, since every face is thin at its corner, and nowhere else. Where
  it stops being within the band, its distance to that face is the band
  itself, which no reading decides, so nothing asks where that is. The
  edge is read instead as a *head* from each such end and a *rest*, and
  nothing asks where one stops and the other starts. Every point of a
  head is within the band of that face, to the model's precision
  ([tolerance.measure]). Today's means: its greatest distance is at most
  the band and ε. The rest is more than the band from that face, as a
  part is. An edge with no rest refuses, unless the coincidence census
  reads it lying in that face or along an edge of it from its two ends
  ([topology.records]). It is then a contact the faces do not share;
  with no record of its own, the gate tells it unrecorded, naming the
  edge and the face. An edge of no extent is its vertex, and is asked
  nothing here.
- **Neither face wholly inside the other's band.** Neither face lies
  wholly within the band of the other. A face is shown not to lie wholly
  within it by one point of the face decided more than the band from the
  other face, and a part or a rest that cleared is such a point. A face
  refuses as within the band only where every point of it is decided so.

**How those distances are read.**
- Each is a distance to the other face itself, never to the surface or
  the curve a cell lies on continued past it ([topology.census]).
- A part, or a rest of an edge, is asked its least distance to the other
  face as trimmed, read on its own pieces. That distance is bounded from
  below over the face's surface less what is decided outside its trim,
  and from above by points decided on the face. So nothing asks where on
  the face the least is attained. More than the band clears the part or
  the rest. A reading inside the band refuses, naming the part, the face
  and the gap.
- A head is asked its greatest distance to the other face, bounded from
  above by points decided on the face.
- A part's or a rest's distance is one between pieces that do not meet,
  and it may refuse. Between cells of the two faces themselves a
  distance only clears.
- These are facts of the two faces. They are enclosed over the faces
  themselves whatever cells the reading refines, and never read off a
  cell the walk holds. Each is refined until it resolves against the
  level it is asked at: the band, or for a head the band and ε
  ([tolerance.measure]).

**A certified pair of cells** is proved to meet only on what the cells
share. No length gates that proof, and it answers for no part of a
boundary. No rate in it is multiplied by a length. Each reading it
stands on is one of two kinds:
- a **sign**, read off its enclosure and held against no band;
- a **distance**, decided within ε where the proof concedes it beside
  what the cells share, and past the band where it stands a piece clear
  of a separator.

**A pair of cells shown to cross.** The proof can also show that two
cells cross. One cell holds two points decided more than the band from
the other face's surface, on opposite sides of it, joined by a path in
the cell that is decided inside its own face; and every point where that
path can meet that surface is decided inside the other face's trim, off
what the two cells share. The two sides are distances decided past the
band, with their signs, and the rest are placements in the faces;
nothing inside the band is read, and no length or count decides it. The
body is told that it crosses, and where. A pair neither certified nor
shown to cross is split if splitting it could show either. If it could
not, by any reading the question has, the pair is refused at once,
naming the contact and the reading it lacks; its recourse is that
reading, not a larger budget. The walk's budgets refuse the rest:
between faces that meet, a touch from one side away from both faces'
boundaries never resolves, and nor does a crossing no deeper than the
band.

**A side, and the order it is read at.** Where that proof parts two
pieces, it shows a *side*. A piece of a face or of an edge touches a
*separator* only on what is shared. Elsewhere it lies strictly to one
side of it. A separator is the zero set of a function the proof chooses:
a face's own surface, a plane, an edge's curve continued past its end.

Follow that function along the piece, leaving what is shared. The
piece's **order of contact** is the order of that function's first
derivative there that is not zero. A piece that leaves the separator at
an angle has order one. A piece tangent to it has order two or more.

The side is read at the order of contact. Over the piece, its offset
from the separator is a *leading term* and a *rest*, and each is read:
- The leading term is a coefficient times as many factors as the order.
  Each factor is zero on the piece only on what is shared, and leaves it
  at order one: a distance from what is shared, or the value of a plane
  through it. The coefficient is the derivative of that order, up to a
  constant. Each is decided one sign, off its enclosure.
- The rest is what the stored data leaves over, the lower orders among
  it, which are zero on what is shared only to within that data. The
  most by which the rest can outweigh the leading term, anywhere on the
  piece, is bounded as one distance and decided within ε. That crossing
  the proof concedes. It is held within ε on its own, beside the error
  of the shared edge or vertex itself; the two are not summed. Order
  zero is among the lower orders: a shared vertex or edge lies on each
  of its faces' surfaces only to within its residual
  ([tolerance.residuals]), so the proof reads it as on a separator
  through it where its offset is decided within ε. Today's means: the
  value of the separator's implicit at the point the corner is presented
  from, over its gradient's length, decided zero at the band; or each
  part read by what already decided it, where a plane face's corner is
  spelled once from what its pair shares (a shared line edge's end, the
  first edge read's where both are shared, else the stored vertex) and a
  plane separator holds that cell by its construction. It is spelled so
  only where tier 3 holds both edges' end pins at the vertex, and
  otherwise from the end of the first edge read. Along the cell the
  offset is zero by the plane's construction. Off the face it is the
  cell's own error as tier 3 decided it, check 5 for the edge and check
  3 for the vertex. The frame's part is zero at each member by the
  frame's type, a rigid motion whose rounding is zero at an enclosure
  scalar. Where the separator is through the vertex and the corner is
  spelled from the edge's end, the edge's end pin and its offset off the
  face are two residuals at one point. Their recorded values are summed,
  each as its decision counts it (an identity nothing, a value read its
  enclosure, a pass at the band the band), and the sum is decided zero
  at the band, so a sum holding two passes never decides.

An order is not enough where its derivative's enclosure holds zero at a
point of what is shared. No smaller cell holding that point changes
that. The next order is then read. Orders one and two are read; a
contact of order three or more is not. The order is the piece's, not its
chart's: it is counted against distance along the piece from what is
shared, so a zero that a chart's parameterisation makes where it
collapses a side is not an order of contact.

At order two the two factors are the same distance taken twice, but for
the case below. A first derivative left over then concedes the
**depth**. Take the derivatives of the piece's distance off the
separator. The depth is (the largest first derivative on what is
shared)² ÷ (2 × the least second derivative over the piece).

Where two faces tangent at a vertex share a crease there (an edge along
which they are not tangent), the two factors differ. One is zero on that
crease. The other is zero on the second crease they share there or,
where they share only one, on a plane that meets their corners only at
the vertex. Along a shared crease the second derivative is zero, so one
distance taken twice would bound nothing.

A tangency is the body's or the proof's. That decides what a failure
means.

**The body's tangency.** Two cells leave what they share along a common
tangent direction. Every separator between them is then tangent there,
so order two cannot be avoided. Each cell leaves a point along its
tangent directions: an edge along one ray, a face along its corner, a
sector of its tangent plane. Two cells' directions meet past what they
share only in these places, taken by the kinds of the two cells
(anywhere else they part, or cross, at first order):
- **two faces at their edge:** their half-planes coincide only where the
  wedge closes, at the edge's end (a cusp or a knife slit);
- **two edges at a vertex:** they leave along one ray, whatever faces
  they bound (one face's corner closed to a horn, or two faces' corners
  sharing a ray);
- **an edge and a face at a vertex:** the edge leaves along a ray in the
  face's tangent plane, inside its corner (on the corner's rim the ray
  is one of the face's edges, the case above);
- **two faces at a vertex:** their corners overlap in one tangent plane,
  so they are tangent along a whole sector of directions. They may share
  one or both of the edges that bound that sector, as the two faces at
  the node of two equal cylinders with meeting axes share both. Along a
  shared edge both hold its curve, so their relative curvature is zero
  there: that zero is what they share, not an undecided reading. Their
  side is its one sign over the other directions their corners share,
  and where it changes sign there the faces cross.

There the second derivative is the two cells' relative curvature across
the contact, and the depth is how deep they could cross beside it. A
cell where either reading does not resolve is split. Where no smaller
cell can resolve it the question refuses, naming the contact; its
recourse is the relative curvature's reciprocal ([tolerance.epsilon]).

Two things are not decided again over a cell. That the two curvatures
are apart is tier 3's fact at an end and at a tied vertex of two faces.
At a tied vertex of two edges tier 3's fact is the side, its direction
and its part: the question does not decide that side again, and reads
the bends over its own cells against it. How far the faces part is asked
by the distances between faces that meet, listed above. Where tier 3 has not
read a tangency of the body, the question refuses, naming the vertex or
edge and the reading tier 3 lacks.

**The proof's tangency.** A cell is tangent to a separator the proof
chose, and shares its leaving ray with no other cell. The body is valid
whichever way the cell bends, so tier 3 keeps no fact of it. At the
proof's tangency, where tier 3 holds no fact, the two readings are the
only ones. Where the side does not resolve, the proof reads the cell
another way. Where no reading presents the cell or a smaller one, the
question refuses, naming the two faces and what they share. It does not
refuse as a tangent contact.

This arises at a face's corner where two of its edges meet at a
*straight angle*: they leave the vertex along opposite rays. The corner
is read from one edge, against that edge's curve continued past the
vertex, and the other edge is tangent to that curve. Where the other
edge bends to the face's side and its depth is within ε, the corner is
read from the one edge. Otherwise the two edges are read as one curve
through the vertex, where the chart has that reading. It asks no angle.

A cell holds none of a face only where it lies off the face. A reading
inside the band refuses as ambiguous, never as Holds or Violated. An
exact value `x` enters the question as `[x, x]`. A stored bracket enters
as itself, and the verdict then holds for the whole family.

**Two solids, each outside the other.** Every piece of either boundary
is decided outside the other solid (DESIGN `[topology.tiers]`). Today's
means goes shell by shell, each shell against one other solid at a time,
whatever it touches besides:
- Where the shell shares a curve or an area with that solid, every piece
  of it ends on that curve or on the area's rim. Tier 3′ reads the side
  of every sheet leaving there, along the whole of it. An area's opposed
  senses answer for the area alone, never for its rim.
- Where it shares only points with that solid, or nothing, it is one
  piece, since taking points out of a surface does not divide it. One
  point of it, off the ties, is decided more than the band outside that
  solid, or their boxes are apart. No side is read at a point tie
  between two solids: at a point tie the gate confirms the point and,
  where two faces are tangent there, how they part.

A curve or an area counts as shared only as a value the side reading
makes, and the verdict on two solids holds an entry for every shell of
each, standing on the embedding question's answer for the pair. So a
side nobody read, or a shell nobody placed, refuses. Two solids whose
meeting a door carried unchanged owe no entry at that door (DESIGN
`[topology.tiers]`, "An op answers only for what it made"). Inside one
solid there is no other solid to be outside of, so there the sides are
read at every tie, points included.

Where two faces' materials meet over an area, a confirmed area record is
a whole reading of that pair, and the question asks it nothing more.

**What a finish asks.** The embedding certificate is one fact per pair
of faces, of the two faces and the cells they share. A finish carries
the fact of a pair it finds unchanged in a finished operand, by
comparing the faces itself, and asks the rest. The gate's fixed work
constant (DESIGN `[tolerance.measure]`) counts only what that finish
asks: it is a backstop against an ask that would not end, not a bound on
a body, so a carried fact costs it nothing and keeps no count.

**Where the code stands against that today.** The certificate is built
and no gate asks it: `AtRestBody` runs tier 3 and confirms the records
it is handed (`work/embedgate/the-at-rest-gate-certifies-embedding.md`),
a finish carries no fact of a pair, and no solid is placed outside
another
(`work/reachhold/census-cross-solid-curved-pairs-undecidable-on-shell-results.md`).

### At-rest census identity (CENSUS-REST-CLOSURE)

**Vertex-on-edge at rest.** The boolean lane refines every vertex-on-edge
event to vertex-vertex before records exist; at rest nothing refines. So
`sweep_vertex_edge`, the asymmetric arm of `ee_bound_backed` and the
edge-on-face bounds read two backings: the event's own `(vertex, edge)`
record (a vertex–edge pair, which a join writes from the v-v record whose
vertex it joined away), and a confirmed face pair that holds the vertex
on one boundary, names a face the edge bounds, and holds the touch in
the closure of its overlap (`Declared::holds`). With neither, the event
is a defect
(`CensusContact::VertexOnEdge` as `UnrecordedContact`). Both are written
before the census runs, never read off the geometry's agreement with
itself.

**World-carrier Door 2 for declared planar pairs.** Two instances of one
part placed apart carry descriptions whose bits differ, and a `Rest`
pair's charts mirror, so one chart is unreachable across instances.
Door 2 therefore answers a declared planar pair on the verified shared
carrier (C3's planar authority) with the one-body parity walk; the claim
is certified within ε at the pair's own extent, not exact.

**Cross-instance curved `Rest`.** The sanctioned shape is a certified
everywhere-within-ε overlap enclosure on the shared curved carrier. The
cylinder arm is built (C3); sphere, cone and torus keep the typed
divergence, with that shape recorded at the refusal site.

**At the assembly layer.** No mate declares a contact. Every touch
between two copies that no carried record backs, mated or not, is no
finding: the gather's census records it (`record_at_rest`) as a row the
coincidence door proves or the `unproven-coincidence` check reports. A
pierce or a same-side crossing between two copies is interference (C6)
(`crates/editor-core/ASSEMBLY.md` A5).

### Crossing backability (MATE-4B-CROSSING)

A **crossing** here is the census event `EdgeEdgeCross`: two coplanar
boundary edges crossing at a point. A *backing rung* decides whether a
declared face pair answers for an event.

**Unified backing strength.** A declared pair answers exactly for its
verified interface: the overlap region, with material opposition being
what "interface" means for a crossing. Unifying down — crossings at
structural strength — would bless transverse interpenetration.

**The `EdgeEdgeCross` rung** (`census::ee_cross_backed`, planar-first) is
the first rung at that strength. A declared pair backs a crossing iff
all of:

- the crossing point lies on both carriers inside both closed trims, and
  both edges lie in both carriers (`pair_holds_point`,
  `pair_holds_edges`);
- the side test answers `OppositeSides`;
- the pair is confirmed, and the crossing lies in the closure of its
  overlap (`in_overlap_closure`).

The pair is found by carrier, not incidence: nothing requires the
crossing edges to bound the declared faces.

**Three-valued side verdict** (`CrossingSideVerdict`). `OppositeSides`
backs. `SameSide` refuses, naming the verdict in the refusal's typed
`side` field; it is interpenetration evidence, which the assembly layer
reads as an interference between two copies at rest, so no bool may
stand there. `Undecided` escalates
`CensusEscalated`. The side is the pair's carrier relation
(`boolean::carrier_pair_relation`, the reading the confirm pass's
`pair_contact` reads the same pair by), read over both faces at each
crossing the pair is asked about: `SameOpposite` is `OppositeSides`, `SameOriented` is
`SameSide`, and two distinct planes answer for nothing. The census reads sides in three
other places. Along one line it reads them by one wedge reading: two
coincident edges' material wedges (pass 5, `line_wedges`, the reading
the Boolean's result gate takes too, and arm 2 for two solids' unrecorded
pair), and an edge lying in a face (`edge_in_face_sides`: pass 4 for a
face of its own solid, planar or curved; arm 2 for a planar face of
another solid), each edge's
wedge from its two faces' sheets at a point, a direction strictly inside
it by tier 3's pinch-corner reading under names of its own, and a face
as the straight wedge its tangent plane makes. Against a planar face,
a wall on its plane is read one order down by `rest::judge`, and so is
every edge with a cylinder or cone face it is a ruling of, that face
read as its chord across the edge (`FaceSector::chord`): the wedge
reading would take such a face's side from its tangent at the edge's
length, where the arc may already have bent back across the plane, and
the chord reading takes it at the face's own lever. A wall on a curved
face's tangent plane refuses in band. Between two solids, a line touch
with a face that is not planar is not read by the wedge reading: the
touch analysis refuses it, as the exclusion step says. Nor is one where
a sheet the reading levers at an edge's length, a wall's or the face's,
runs shorter than that length: a sign read past the sheet's own end
could decide a touch the geometry leaves in band, so the touch analysis
reads it at its own scale (`TouchSite::along_a_line`). The other two
places read through the touch analysis's `rest` module: arm 2's touches
between two solids at a point (`TouchSite::verdict_at`, by
`rest::judge`); and every point where one
solid touches itself, its whole link there (`sweep_self_touch_points`,
by `rest::one_material`), a link holding a curved face, a face with a
curved edge held at its corner, a planar face with a spline edge, or a
point tied inside a curved edge read as its faces' tangent cones
(`FaceSector::tangent`) where their first order decides, one order
down where it ties at a cusp corner or along a ray
(`link::second_order`), two sheets on one wedge read as the lens or
lune their bends make, two planar faces on each other refused as the planar link
refuses them, a cone's apex read as the nappes of its rulings, and refused
undecided where none of these decides (`BoundaryCrossesItselfUndecided`,
its cause the reading's; no such point is passed). Every other use of a
face's normal in the coincidence sweeps is sense-invariant.

The self-touch points the tangent reading refuses, by the cause each
names (`TouchUnread`):

- **in band** (`InBand`): a sign at first order or one order down that
  the band leaves undecided, in band or moved there by the first
  order's charged residue (below);
- **no tangent plane** (`CurvedUnread::NoTangentPlane`): a vertex in the
  band of a cone's axis; a face held inside in band of its axis, centre
  or apex (`census::vertex_normal`, `census::foot_normal`); a cone's
  apex its nappes do not decide (`rest::whole_nappes`, `rest::at_apex`):
  a nappe not held whole (one half alone, halves on two carriers, of two
  senses or with rulings read together), a ruling decidedly on the other
  nappe, a horn beside a nappe, a half-plane cutting one, a needle
  inside no other nappe with no rest round it to read its void against,
  an axis read on a sector of the rest rather than in a region, or
  nappes round one that make no chain (`rest::nesting`; no decided
  geometry reaches it, since two nappes holding a third are nested or
  across each other, and the arm refuses rather than guesses);
- **no sector arm** or **not placed** (`CurvedUnread::NoSectorArm`,
  `CurvedUnread::Unplaced`): a corner face `sector_face::resolve`
  refuses, a surface with no sector arm or a spline edge with no chart
  image (a spline corner on a crease reads its sector's side, or
  refuses by the crease's own standing, not here);
- **unreadable** (`CurvedUnread::Unreadable`), every other structural
  refusal of the reading: a cusp corner whose edges' bends read Zero
  apart (`second_order::cusp`); a horn that closes no ring along its ray
  (a horn beside a sector there that caps no lune), a ring of two horns
  or one that bounds no convex polygon, a horn's edge leaving its
  face's plane at first order, two rings along one ray, a thorn or
  needle read on a sector of the cone rather than in a region, or a
  needle with no sector round it (`second_order::thorns`); a spline
  face held off a corner, or held inside with no carrier frame for its
  fan; a face whose normal at the foot or whose reach does not read; a
  curved edge with no certified curve; sheets along a tied ray that one
  order down meet, fewer than two sheets there, or a curved sheet
  holding such a ray inside it with no certified bend
  (`second_order::parts`); two whole tangent planes on one plane (two
  kissing balls at any pose included, `rest::first_order`); two sectors
  lying on each other where one is no plane and no lens or lune reads
  them (`rest::one_material`: a sheet on a whole tangent plane among
  them, but one on a planar face along a line, below); a sheet on a
  planar face along a line whose ray another sector holds inside it
  (`second_order::along_a_line`); a lens or lune whose bends do not decide
  it (a pinch read off Zero, ends or middle read decided but disagreeing,
  a polar value Zero beside a curved pinch, a cap facing the wrong way,
  a face with no certified bend: `second_order::kind`), a sector in two
  pairs (`second_order::lenses`), or a lens or lune of the wrong kind
  for the region the link round it gives it (`rest::lensed`).

Two planar faces lying on each other are no such point: the link refuses
them `Degenerate`, as the planar link does.

The tangent reading is the germ's (`rest::first_order`). Under the
blow-up `q ↦ p + (q − p)/t` the faces about `p` tend in C¹, as
`t → 0`, to their tangent sectors, planes and bounds both. A reading
decided to a strict sign holds under every small enough perturbation
of the planes and rays; a reading decided Zero is taken only where the
faces keep the coincidence themselves (a shared edge, two line edges on
one line, two circle edges on one circle, a line on a cylinder's ruling, a line edge in a planar face's
plane), and every other bound on another sector's plane, inside it or
on its bound, refuses, as do two whole tangent planes on one plane.
What is left is a cone in which each two sectors meet in a ray they
share, cross along a line inside one or both, or meet only at `p` (a
bound on the other's plane outside it among these: that sheet does not
reach the direction; and coplanar sectors that are disjoint or meet at
a shared edge at dihedral π, graphs over complementary domains of one
plane), each of which survives the perturbation. So the cone's verdict
is the faces' at every small enough scale: the germ's, which is what
the link claim is about.

Where the first order ties along a ray `u` — a cusp corner, whose two
edges leave along it, or a bound lying on another sheet's plane where
the faces keep no coincidence — the reading goes one order down
(`link::second_order`). Cut the faces square to `u` at distance `s` and
scale the cut by `2/s²`: as `s → 0`, an edge leaving `p` along `u`
with curvature vector `κ` meets the cut at `κ`, and a face whose
tangent plane holds `u` meets it in a straight line of the face's
outward normal `m` through its edges' points; a face whose tangent
plane does not hold `u`, or holds it outside its sector, leaves the cut
for good. So the germ about `u` is the cut's picture along the ray:

- **a cusp corner** is a horn where the edge back into the vertex
  stands left of the edge out (`(κ₁ − κ₀)·(m × u) > 0`), the face the
  segment between them; the whole turn but a horn where it stands
  right, the face its line less that segment, and a sector of the whole
  turn at first order;
- **a ring of horns** (each meeting the next at the edge back into it)
  is a polygon; where every vertex off a side stands strictly on one
  side of that side's face, the same side throughout, the polygon is
  convex and simple and its faces' normals all point out of it (a thorn
  of material) or all into it (a needle of void). The cone of the
  link's sectors must read the ray decidedly outside its material for
  a thorn, inside it for a needle, so no sheet of the cone comes near
  it and the windings either side of the polygon differ by one;
- **sheets along a ray where a bound ties** are half-lines from their
  edges' points into their sectors, planar sheets through the ray whole
  lines through the point, and curved ones whole lines through their
  normal sections' curvature vectors along the ray; where no two meet
  but at an edge's point they share (without folding there), they are
  curves bounding the material on their outward sides, and the cone,
  which sees them meet on the ray as edges meet, reads the faces'
  winding about it as the cut does.

Each such sign is the bend's Taylor term at the arm `l` in metres
(`Δκ·l²/2`), decided with the first order's residue there charged
(`Reading::charged`): the two departures' parting off the plane it is
read against (`δ·l`, decided zero), the ray's lean off a plane it lies
on, and a sheet's lean along a line it runs on at first order. The
sign of `Δκ` is jet data at `p`, and that is all the reading claims:
nothing here bounds the third-order terms out at the arm, and the
argument does not need it. What the charge buys is that the residue
the first order left cannot reverse that sign at any scale the band
resolves. The residue's part grows as `δ·s` and the bend's as
`Δκ·s²/2`, so the bend's outweighs it above `s₀ = 2δ/|Δκ|`. With
`|Δκ|·l²/2 − δ·l` past the escalation `K·zero` (`K` the band's
escalation over its zero) and `δ·l` within `zero`, `s₀ < l/K`; and
below `s₀` each term is at most `δ·s₀ ≤ (δl)²/(|Δκ|l²/2) ≤ zero/K`:
inside the band. A sign the charge leaves in band, and a thorn whose
ray the cone round it does not read decidedly inside or outside its
material, refuse in band. Refused as unreadable: a picture whose sheets
meet; a horn beside a sector along its ray, but a lune's cap (below);
and a curved sheet holding a tied ray inside it whose face has no
certified bend.

**A thorn read inside the material is a crossing** (`second_order::thorns`,
`rest::one_material`). A ring read as a polygon whose ray the cone of
the link's sectors reads decidedly inside its material for a thorn, or
outside it for a needle, crosses, where every other ring reads and the
sectors read one material by themselves (two consecutive windings, the
material the higher). The ray is decidedly off every sector, as the
material read round it requires (`Cone::reads_over`): off its plane,
or on it but decidedly outside its wedges. Either way the sector's
directions stand an angle `δ > 0` off the ray, so at distance `s` along
it the sector keeps at least `s·sin δ` away, while the cut's picture
(the polygon, scaled by `2/s²`) spans `O(s²)`. So no sheet of the cone
comes near it at any small enough scale, and the cut's whole picture
about the ray lies in one region of the sectors:
the higher winding for a thorn read inside, the lower for a needle read
outside. Inside the polygon the winding is one more than round it for a
thorn (its faces' outward normals all point out of it) and one less for
a needle: a third value. The polygon is the germ's one order down at
every small enough scale `s` (each side's sign the bend's, decided with
the residue charged), an area of order `s⁴` in the cut at `s`, so the
third value meets every neighbourhood of the point, and three windings
are no one material. A cone of no sector places no polygon: a thorn
alone rests, and a needle alone refuses as unreadable. Where the sectors
cross, the link crosses; where they refuse, so does it.

Two sectors of one wedge each, lying on each other the other way round
(each one's rays on the other's, on its plane, so their outward normals
are opposed), not both planes, and bounded at both ends as their faces
keep it (by one edge, or by two lines on one line), are one wedge to
first order: a **lens** (`second_order::lenses`). One order down each is
its face's graph over the wedge, `h(u)·s²/2` along the first's outward
normal `m` at distance `s` along the unit `u`, `h` the face's normal
section's acceleration (`bound_side::FaceBend::section`). Both faces
hold both bounds' curves, so each curve's curvature vector along `m` is
both faces' normal section along it (Meusnier), and `q = h₂ − h₁`, a
quadratic form on the plane, vanishes along both bounds `u₀`, `u₁`: it
is a multiple of `(u × u₀)·(u × u₁)` along `m`, of one sign across a
wedge under half a turn. Read along the wedge,
`q((1 − t)u₀ + t·u₁) = b₀(1 − t)² + 2b₁t(1 − t) + b₂t²`; each bound must
read its `b` Zero, and the lens's sign is the polar value `b₁` read as
the gap it makes along the unit middle, `b₁/(1 + cos φ)` (`φ` the
wedge's angle; the middle direction `(u₀ + u₁)/2` is shorter than a
unit), at the arm with the two planes' parting at the middle charged:
positive, each sheet on the other's outward side, a void between them;
negative, a sliver of material. With `|b₀|, |b₂|` within the band's
zero `z` at the arm, a sign other than the middle's takes by at most
`z`: there the sheets lie within the band of each other, beside the
edges they share. A bound or a middle in band refuses in band; a face
with no certified bend, a bound read off Zero, or a sector in two pairs
refuses as unreadable; a pair one
of whose sectors runs on past the wedge, or is capped by a horn, is a
lune (below).

A link with lenses is read as its remainder, its other sectors and its
horns (the horns read as thorns against the remainder's cone, which the
lenses' doubled sheets would cloud), with each lens cut out of the
remainder's material or added to it (`rest::lensed`). No other sector
crosses a lens's wedge (a crossing, confirmed in the ball); no horn's
ray lies on its closed wedge or in band of it, since such a horn may
enter the lens one order down, which is not read: that refuses in
band; the remainder reads one material; and each lens's middle reads
decidedly inside that material for a void and outside it for a sliver.
Another sector reaching the wedge is refused before this: a ray of it
strictly inside the wedge and off its plane meets the wedge as a
crossing read in band, and one on the wedge's plane or bound, a sheet
in the lens plane holding the wedge among them, is a tie the first
order reads one order down, where the lens's two sheets fold along
their shared edge (`second_order::parts`). A remainder of no
sector and no horn has no material to read, and its lenses are then all
of one kind. So no sheet but its own meets a lens off `p`, the lens lies
in one region of the remainder, and cutting it out or adding it moves
that region's winding one step toward the other value: the windings
stay two consecutive values. A lens of the wrong kind for its region
refuses as unreadable.

A pair need not be bounded by one edge at both ends. Two sectors on one
wedge `W`, from `u₀` to `u₁`, of opposed outward normals and not both
planes, `W` the whole of one of them and the first or last wedge of the
other, are a **lune** (`second_order::lenses`) where each end of `W`
closes in one of three ways:

- a **pinch**: both sectors bounded there, by one edge or by two lines
  on one line. Both faces hold the curve, so `q` vanishes along it
  (Meusnier), and reads Zero;
- a **cap**: both bounded there by the two edges of one horn along that
  ray (`link::Horn`). In the cut there the horn is the segment between
  the two sheets' points, and it closes the region between them; its
  outward normal must face into `W` for a void and out of it for a
  sliver;
- a **mouth**: the other sector runs on past the end, a ray of its fan.

A lens is the pair with both ends pinched; one reader takes both
(`second_order::kind`). Along `W`,
`q((1 − t)u₀ + t·u₁) = b₀(1 − t)² + 2b₁t(1 − t) + b₂t²`, with
`b₀ = q(u₀)`, `b₂ = q(u₁)` and `b₁` the form's polar value on `u₀` and
`u₁`. A pinch reads its `b` Zero; a cap or a mouth reads its `b` decided,
one sign `σ` for both, at the arm with the two planes' parting along
that ray charged (the ray's distance off each); and `b₁`, read as the
gap `b₁/(1 + cos φ)` it makes along the unit middle, reads `σ` with the
parting at the wedge's middle charged, deciding `σ` where no end is
open. That gap bounds the dip `b₁` can make anywhere along `W`. Then `σ·q` falls below zero by at most the band's zero `z` at the
arm, and only beside a pinch, so the sheets do not cross over `W` to
second order: positive `σ` is a void between them, negative a sliver.
Reading the ends alone would not do: a form positive at both ends of a
wedge can be negative inside it, and `b₁` is what rules that out.

Beside a pinch, where `b₀` vanishes, `b₁` must be decided: with `b₁`
zero too, the sheets' parting near the pinch's ray is left to third
order, and two curves on both faces may leave the point along that ray,
the pinch's edge and another inside `W`, where the sheets cross (a torus
and a cylinder tangent along a curve can meet so). Such a pair is
refused undecided: no reading here decides it, crossing or rest. Two exceptions
keep `b₁` Zero: a lune with no pinch, whose form is
`b₀(1 − t)² + b₂t²` of one sign over all of `W`; and one whose every pinch
is two lines on developable faces (planes, cylinders, cones). Such a
face's tangent plane is one along each line it holds, so the two faces
are tangent along all of the pinch's line, their parting `t²` times a
function whose value at the point is `b₂`'s sign.

A lune is read with the lenses (`rest::lensed`), the remainder holding
its pair less `W`: the sector that runs on past a mouth, cut short there
and bounded by the other sector's edge along that ray, and neither sheet
over `W`. Crossing both sheets over `W` changes no winding, so off the
lune the link's windings are the remainder's. At a mouth the sheets'
tie is read in the cut by `second_order::parts`, so the lune opens there
into the region the remainder gives it. `parts` does not read the horn
between a cap's two sheets, so a cap whose ray another sheet reaches
(the sector that runs on past a mouth included) refuses in band,
whether or not that sheet enters the lune. Each lune's middle then
reads as a lens's does, against the remainder's material.

A lune is found only where the sector that runs on past a mouth has a
ray of its fan at the mouth. A face's corner fan turns at quarter turns
from its edge out (`link::corner_fan`), so with that sector's edge
turned off a quarter from the other's the mouth falls inside a wedge,
and the pair is refused undecided, in that pose only.

The sector that runs on may also be a planar face's whole plane, the
point inside the face, with a curved sheet's one wedge `W` on it the
other way round, bounded at one end by a line edge: **a sheet on a
planar face along a line** (`second_order::along_a_line`). The ridge of a
cylinder wall tangent to its floor along its tip ends so. `W`'s two ends
close as follows.

- A **line**: the sheet is bounded there by a line edge. The line lies
  in the plane as the faces keep it (first order's line edge in a planar
  face's plane), so both faces hold it and `q` reads Zero along it
  (Meusnier), as at a pinch of two lines. The plane runs on past it.
- A **mouth** at the other end: the plane runs on past the sheet's edge
  there, and `b` reads decided, `σ`.

`b₁` then reads as beside a pinch: `σ`, or Zero where the sheet is
developable. A cylinder or a cone holds the line as a ruling, its
tangent plane one along it and at `p` the planar face's, so the two
faces are tangent along the whole line and the sheet's form is
`κ(u·g)²`, `g` square to the ruling: one sign over all of `W`, zero
along the line alone. So the sheets part over `W` as a lune's do. The
remainder holds the plane less `W`, the rest of its turn from one end
round to the other, bounded at each by the sheet's edge there. Cutting
the plane along the line would hide a sheet that crosses it there, so no
other sector may hold the line's ray inside it: such a link refuses. A
sector bounded along the line leaves the plane at an angle `δ > 0` (in
the plane it is a slit, a second pair or a sheet on a sheet, each
refused). Leaving on the sheet's side, it stands `t·tan δ` over a point
`t` from the line where the lune is of order `t²` thick, so it stays
out of the lune. Leaving through the plane, into the planar face's
material, it crosses the face along the line, and that is not what the
angle rules out: it is refused by the lune's kind against its region
(`rest::lensed`). The remainder then closes the plane's rest against
that sector below the plane, so the wedge's middle reads outside the
remainder's material, and a void lune needs material round it. Not read, and
refused as sheets lying on each other: a sheet on a curved face's whole
tangent plane, and one neither of whose ends, or both, is a line.

Two planar sectors on one plane holding a common area, a slit or a
sheet doubled, are the faces' own geometry and no tie: two planes are
their faces' own, and each face fills its tangent sector near the point
off its bounds, so the faces hold that area whatever else the link
holds. Such a link refuses `Degenerate` before any tie, horn or lens of
it is read (`rest::slit`), as the planar link refuses the same two
faces: the solid touches itself over an area there, which tier 3′ does
not read.

Two circle edges leaving the point along one ray, a bound lying on
another sector's bound, are kept as their faces keep them where their
curvature vectors read Zero apart one order down at the arm, off the
sector's plane and square to the ray in it (`second_order::one_circle`,
`rest::kept_bound`). A point, a tangent and a curvature
vector fix a circle, and every derivative of a circle's arc-length
parametrisation is a polynomial in its tangent and its curvature vector,
so two arcs agreeing in both to the band part along the arm by what those
zeros leave, scaled by a factor that tends to one as the arm shrinks
against the radius: the band's coincidence, as two lines on one ray part
by what their zero leaves. No order of the cut parts two such arcs, whose
points coincide at every order, so the reading one order down would tie
them for good. Two arcs of other conics are not kept so: a point, a
tangent and a curvature vector do not fix an ellipse.

A cone face's corner at its apex has no tangent plane, and needs none: a
cone is its own tangent cone at its apex, so near the point the face is
its rulings exactly, at every scale its corner reaches (`link::ApexLobe`,
`rest::at_apex`). The reading takes a nappe the link holds whole: one
corner whose loop leaves back along the half-edge it came in by (a spur,
the whole turn), or two corners on one carrier and of one sense, each
bounded by the other's two edges, whose rulings are decidedly apart, so
that each turns under a whole turn and the two together exactly one; and
every ruling of every corner, at the arm, decidedly on the one nappe,
ahead of the plane through `p` square to the axis (one in band of that
plane refuses in band). The census reads bodies that may be
bad, so a corner with a ruling on each nappe, which no valid body's edges
make, is read here rather than assumed away. The
nappe bounds the solid cone `C` of its rulings, convex since its
half-angle `α` is under a quarter turn; the face's material is `C` (a
thorn) or what lies round it (a needle of void). At the arm `l` (the
corners' least reach) the rulings meet the circle about the axis point
`c = p + a·l·cos α` (`a` the nappe's unit axis) of radius `ρ = l·sin α`,
whose heights off a plane through `p` of unit normal `m` are exactly
`m·(c − p) ± ρ|m × a|`. So each other sector's plane is read at `c` with
`ρ|m × a|` charged (`Reading::charged`): a decided sign puts every ruling
on that side past the band, and `C` meets the sector's plane only at
`p`. With every plane so read, `C` meets no other sheet but at `p`; the
other sheets are their faces' tangent sectors, a strict side holds under
the blow-up as the first-order reading says, and the nappe is its own
blow-up. So `C`'s directions lie in one region of the rest of the link,
which must read one material by itself (`one_material`) and read the
axis decidedly outside its material for a thorn, inside it for a needle:
crossing the nappe then moves the winding by one, into the other of the
rest's two values, as at a thorn. A whole plane about the point (a face
holding it inside) with rulings decidedly on both sides, read at the two
rulings farthest either way (real points of the face, read only where
the spread `ρ|m × a|` is decided, so the direction toward them reads),
crosses the nappe along the rulings between: a crossing. An axis read
decidedly on the other side of the rest's material is a crossing too:
`C` lies in one region of the rest, which reads one material, and that
region winds the rest's higher value for a thorn read inside it, its
lower for a needle read outside; crossing the nappe into `C` moves the
winding one further, to a third value (into the face's material for a
thorn, out of it for a needle). `C` is the face itself at every scale
its corner reaches, a solid cone of half-angle `α > 0`, so the third
value meets every neighbourhood of `p`. A link of no other sector has no
rest to read against: a thorn alone rests, and a needle alone refuses.
Refused as having no tangent plane: a nappe not held whole, a second
apex, a horn beside the nappe (its ray may lie in `C`, which no region
holds), and a sector whose plane cuts the nappe and whose wedges may
pass it by. A plane whose side the charge leaves in band, a plane
tangent to the cone along a ruling among them, or rulings in band of
each other, refuses in band.

A link may hold several nappes: two cones' apexes at the point, or both
nappes of one carrier (`rest::whole_nappes`). The lobes are grouped into
nappes, each held whole as above about its own axis, all read at one arm
`l`, the lobes' least reach, and each against every sector's plane as
one nappe is. Two nappes `Cᵢ` and `Cⱼ`, of unit axes `aᵢ`, `aⱼ` an angle
`θ` apart and half-angles `αᵢ`, `αⱼ`, are read by where `Cⱼ`'s rulings
stand against `Cᵢ` (`rest::rulings_against`). A point at the arm an
angle `ψ` off `aᵢ` stands `l·sin(αᵢ − ψ)` inside `Cᵢ`: positive exactly
inside it, and no larger in size than the point's distance from the
nappe. `Cᵢ` is a surface of revolution, so that height is read with the
point turned about `aᵢ` into the meridian plane of `Cᵢ`'s first ruling:
the distance of `p + l(cos ψ·aᵢ + sin ψ·e)`, `e` the unit toward that
ruling square to `aᵢ`, from the cone's tangent plane along the ruling
(inward unit normal `aᵢ·sin αᵢ − e·cos αᵢ`). Over `Cⱼ`'s rulings `ψ` runs
from `|θ − αⱼ|`, the near ruling, to `θ + αⱼ`, the far one (while that
is under half a turn), and `sin(αᵢ − ψ)` falls as `ψ` grows to
`αᵢ + π/2`. So:

- the near ruling read decidedly outside `Cᵢ` puts every ruling of `Cⱼ`
  outside it, past the band;
- the far ruling read decidedly ahead of the plane through `p` square
  to `aᵢ` (so `θ + αⱼ` is under a quarter turn, and the ruling read is
  the farthest) and decidedly inside `Cᵢ` puts every ruling of `Cⱼ`
  inside it, past the band: `Cⱼ` lies in `Cᵢ` and meets its nappe only
  at `p`;
- the near ruling decidedly inside with the far one decidedly outside,
  or decidedly behind that plane (some ruling of `Cⱼ` stands so, and all
  of `Cᵢ` is ahead of it), has rulings of `Cⱼ` on both sides of `Cᵢ`'s
  nappe. Both nappes are whole and are the faces themselves, so the two
  faces cross along a ruling between: a crossing.

Each two nappes must read apart (each one's rulings outside the other)
or nested (one's inside the other); any other reading refuses in band,
two nappes tangent along a ruling among them. A nappe is its own
blow-up, so nothing is charged but the ties' slack. Each nappe then
bounds a convex cone that meets no sheet of the link but at `p`, and the
cones are disjoint or nested, so the windings are read off the nesting:
crossing a thorn's nappe inward raises the winding by one, a needle's
lowers it. A nappe inside no other must read its axis as one nappe
does, outside the rest's material for a thorn and inside it for a
needle; a nappe whose least nappe round it is a thorn must be a needle,
and the other way round. Any other is a crossing: its cone less the
nappes nested in it, which are strictly smaller, is a solid angle that
winds a third value. With no other sector, nappes inside no other that
are all thorns rest, and a needle among them refuses.

The chord reading is the cross-section's (`FaceSector::chord`). A
cylinder or cone face along a line edge of it, the edge lying in a
planar face `F` of its own solid, is cut at `p`, the middle of the cell
read, by the plane square to the carrier's axis: a circle arc of radius
`ρ` from `p`, tangent `h` into the face, to the face's real point `q` at
the lever `ℓ`, inside the face's clearance. On the arc
`x(φ) = p + ρ((1 − cos φ)·b̂ + sin φ·ĥ)`, with `b̂` toward the axis, its
signed height off `F` (positive on `q`'s side) is
`ρ((1 − cos φ)·β + sin φ·τ)`, `β = b̂·n̂` and `τ = ĥ·n̂`. A circle meets
`F`'s line in the section once more at most, so where `h` and `q` read
one side of `F` the arc between them lies on it. Where `h` reads Zero,
`|τ|·ℓ ≤ z` (`z` the band's zero), and an arc tilted away from `q`'s
side (`τ < 0`) dips toward the side opposite `q`'s by
`ρ(√(β² + τ²) − β) ≤ ρτ²/(2β)` before it crosses back. `q` decided at
`K·z` gives `ρ(1 − cos φ_q)·β ≥ K·z + ρ·sin φ_q·|τ| ≥ K·z`, and
`ρ(1 − cos φ_q) = ℓ²/(2ρ)`, so `β ≥ 2ρKz/ℓ²` and the dip is at most
`z/(4K)`: inside the band, at every `K > 1`. The lens between the arc and
its chord then lies on `q`'s side of `F`, and no other sheet of the edge
enters it (`chords_clear`, the one door the stand-in leaves by), so the
half-plane from the edge through `q` bounds a wedge that meets `F`'s far
side exactly where the face's does, and `rest::judge` reads it as a
planar face. A cylinder is the same along its ruling. A cone's sections
along the edge are one another scaled about its apex, which `F` holds as
it holds the edge's line; the reading holds along the cell only where
the apex lies off the edge, on or past one of its ends, which the reading
reads (an edge through the apex meets a strip point-reflected through
it, on `F`'s other side). Then the cell, `p` its middle, stands within
twice `p`'s distance of the apex, and the dip at most doubles, to
`z/(2K)`.

**Confirmed pairs.** Every face-pair rung (`Declared::confine` around the
vertex–vertex, vertex–edge, vertex–face and edge–edge lanes,
`Declared::holds` in the face-pair arms of `ee_bound_backed` and
`ef_bound_backed`, and the crossing rung) reads the confirmed pairs:
each face–face record that passes Door 1 and reaches `PositiveArea` at
Door 2 (`pair_verified`), or that the confirm pass's own reading
confirms (a point touch, or the tangent line two carriers derive), and
each planar pair of two solids the census finds meeting over an area
(`planar_face_pairs`), recorded or not. A confirmed pair is decided
once, and a touch of a cell bounding one of its faces against a cell
bounding the other is part of it where the touch lies in the closure of
their overlap (`in_overlap_closure`): over an area, the faces' cones at
the touch share material; along a tangent line, the line runs from the
touch into both faces; at a point, the touch is at it. There the pair
answers for the touch, an in-band reading included; elsewhere the touch
is decided as a pair of its own, and a place the census cannot read is a
`CensusUndecidable` naming the two cells. A vertex inside the other face
of a pair meeting over an area, and an edge's run through it, lie in the
closure by incidence (`vf_face_backed`, `pair_edge_face`). A record
whose pair does not confirm answers for nothing. The crossing rung's side test reads the
recorded pairs as well as the confirmed ones, so a declared pair holding
a crossing with the materials on one side names `SameSide`; it backs only
through a confirmed pair.

**Unread pairs.** Two planar faces of two solids whose carriers Door 1
reads in band are one pair too, which the census cannot look at
(`planar_face_pairs`): an escalation the sweeps find of a touch of a
cell bounding one of its faces against a cell bounding the other is
the pair's one `CensusUndecidable`, naming the two faces, and nothing
of the cells' escalations is reported (`Declared::absorb`); a decided
finding of them stands. An escalation of two other cells is dropped
as a reading of such a touch (`drop_shadows`) only where their
closures hold the touch's two cells, they meet at one point in band of
both, and each end of either is in band of both too or decidedly off
the other cell; two cells with no one meeting point (an edge along a
face) may have escalated anywhere along them, and that escalation
stands. The finding's reason says whether the
pair may hide an overlap. An opposed pair in band hides none thicker
than the band: its two materials lie on either side
(`Undecidable::ThinInBand`). The census reads how deep a corner of one
face sinks into the other's solid (`opposed_sink`): a pair one corner of
which sinks past the band's edge, or whose reading of the depth spans
past it, as over a box wider than the band, reads `MayOverlap`. An aligned pair has both materials behind
both faces, so where the two share area the solids overlap: it is an
overlap where the region door reads a positive area, `ThinInBand` only
where they share no area thicker than the band (`thin_overlap`), and
otherwise `Undecidable::MayOverlap`, as is a pair whose Door 1
escalated; the flush arm's own in-band findings of an aligned pair read
the same (`aligned_unread`). Arm 2 reads a `ThinInBand` finding as blocking nothing, its
material test does not refuse on a vertex of such a pair's touch, and
`census_uncleared_solids` leaves the solids' other touches to be
recorded at rest; a `MayOverlap` finding blocks them. The flush arm
leaves Door 1's in-band pairs to the census.

An aligned pair on a carrier Door 1 decided whose area does not read
is an unread pair too, unless it reads no overlap another way: where
the region door reads the area only less the holes of either face, to
a sign its gate cannot use, the faces' own reading answers, and two
faces the census's separation reading proves apart share none
(`aligned_area`). Its finding says the cause the reading met
(`AreaUnread`): an undecided meeting reads `ThinInBand` or `MayOverlap`
as above, and a deduction, a reading not built, a kernel fault or the
region door's typed refusal reads `MayOverlap`. An undecided meeting
that may hide an overlap, and a kernel fault, are the pair's one
finding whether or not a touch of its cells escalates, pushed before
arm 2 runs, so arm 2 reads it as standing. A thin meeting hides no
overlap thicker than the band. A deduction, a reading not built and a
region door's search not made decide nothing of the pair; they are
found, as an in-band pair is, where a touch of their cells escalates,
and otherwise rest on arm 2's reading of line-bounded faces and arm
1's of arcs, as before. The flush arm says the same finding of the
same pair, and at rest the two are held once (`with_flush_findings`).

The edge-on-face lane cuts an edge at every boundary vertex on it and
every place a boundary edge crosses it, each placed in metres along
both (a crossing within the band of an arc's end is that end's vertex),
and refuses a face whose spiric or spline edge it cannot clear, so no
cell spans the face's boundary on a decided reading.

**`EdgeFacePierce` stays categorical.** A transverse dive is
interpenetration, and no record backs it. Inside one body the
recourse is separating the solids or making the crossing a boolean's
working state; at rest between two copies it is interference evidence,
reported as ASSEMBLY A5's interference finding.

**The `interior_witness` schedule.** A flush seat's trims share a
boundary, so the region walk refuses `TouchingBoundary`; the witness rung
turns that refusal into `PositiveArea` by certifying one point strictly
interior to both trims (`contfp`, both faces' rings). Candidates are
uncertified hints in two stages — the trims' own landmarks, then the cell
centres of the vertical decomposition of both boundaries
(`decomposition_witness`) — each certified at use, so the schedule
affects only what declines, never what certifies. A schedule stopped by
one of its two caps refuses typed, one face per cap:
`WitnessSegmentCapExceeded` (over `WITNESS_SEGMENT_CAP`, nothing probed)
and `WitnessCellCapExceeded` (`WITNESS_CELL_CAP` probes made, cells
left). The rung runs on both chart paths, the shared chart of two faces
on one surface included. A decline carries the walk's refusal and is
never an empty overlap. The census's flush arm, on that refusal, reads
the two faces itself (`census::planar_interiors_meet`): no vertex of
either strictly inside the other, no proper edge crossing, and no
shared material at a boundary touch certify the interiors apart, which
is a flush row. A meeting is no row, and a reading it cannot take is the
pair's `CensusUndecidable`.

## What a split reads of a face at a vertex on its plane `[topo.split-face]`

Where a face meets a split's plane at a vertex, the split acts on it
only on a claim about the face's own points
(`crates/geom-core/README.md`, "The consumed extent"), or on the wedge
of an edge: one that lies on the plane, or the one the cut would leave.
How the plane stands to the face's tangent plane at the vertex licenses
no act by itself. The acts, in order:

- **The face lies in the plane** where its region is `AllZero` against
  the plane, whatever its kind. It goes whole with its material.
- **The cut leaves a knife edge** where the material between the plane
  and the face has a wedge of angle zero at the vertex. This is the
  reading tier 3 makes of an edge (a crease or a tangency, above), taken
  across the edge the cut leaves, over the face's own run from the
  vertex. Where the plane does not lean across the face, it is a
  tangency. At a cone's apex it is taken along each ruling on the plane
  that bounds a sector of the face there. A split leaves on a tangent
  line what any op does (C7): one cusp edge per crescent of material,
  legal where tier 3 decides it. It refuses in band where neither a
  crease nor a tangency is decided. No split builds the cusp edges yet
  (Open, below), so a tangency refuses as unbuilt. Today only a
  cylinder's or cone's face with its material outside can leave one. The
  rest of that edge is tier 3's to read, on the result.
- **An edge on the plane with a corner goes by its own wedge.**
- **An edge on the plane without one goes to the side its neighbours
  about the vertex both lie on** where every face beside it is
  `AllOnSideOrZero` there over its region; so does a direction drawn in
  a face whose own side is not decided. Otherwise the split refuses: as
  two readings that disagree where a known point of the face stands on
  the other side, and else in band or unread.

Two acts that give one thing two sides are a disagreement, and refuse;
so is a face `AllOnSideOrZero` of one side with an edge at the vertex
read on the other. Nothing else is asked of a face, so one that only
crosses the plane owes no claim.

## One record per coincidence verdict `[topo.one-record]`

A verdict that faces lie on one carrier ends with them on one surface
record (DESIGN `[coincidence.door]`). An act decided from values moves
a face only onto a record it read that face's cells against
(`[verdicts.closeness]`); a structural verdict is one record already and
reads no extent.

- **`[topo.one-record.token]` The class reading mints a token**
  (`one_record::OneRecord`, `one_record::mint`). Pair verdicts propose
  which faces may be one and never compose; the token is minted only by
  a reading of the proposed class whole. It holds the record kept and
  each record it retires onto it, each with how their charts face and
  its moved set. A record's moved set is each decided face that wears
  it, every fragment of it, and every face joined to one of these by an
  edge across which the two wear one record, to closure
  (`one_record::moved_closure`). The closure starts from the faces that
  move, stays on their record, and never follows an edge both of whose
  sides are one face (a seam, a strut). A record holds the class where,
  for every face the act moves when that record is kept, two readings
  are Zero against it over the region the face covers: each cell where
  it is, and the face's own description against the record. Each cell
  is read with the write gate's own instruments, each spelled once for
  the gate and the class, so a cell held here passes those readings of
  it against the kept record after the act (`[topo.one-record.act]`):
  each vertex by the point-to-surface residual (a plane's offset on a
  plane); each certified edge's residual at every certification sample
  (`attach::edge_sample_residuals`), which the edge certificate's
  per-sample check reads of a carried edge's carrier and, on a plane,
  the re-chart's boundary check reads of an unvouched side's interior;
  a carried edge's stored witness by the same residual, as the
  certificate reads it; and each certified edge whole by the within-band
  reader as the edge certificate reads one operand
  (`geom_brep::edge_operand`). The gate reads each edge by one of these
  according to how the act restates it, so the class reads every edge
  by all of them. An edge that reader reaches no verdict on refuses
  typed; a null scaffold edge is zero long, its locus its ends. For two planes the description
  reading is a distance from a plane, affine in the point, so it is
  bounded over the face's region by its largest over the face's
  boundary: at each vertex of its loops (scaffold-chord ends and the
  interior vertices a merge then deletes included), and over each
  certified edge: a line at its carrier's two ends, any other kind at
  the ends of the function's range over the edge's cover (`edge_cover`,
  `Cover::range_along`), a sound bound whatever the edge's kind. An edge
  with no cover reads nothing and refuses typed. A stored vertex lies
  only within ε of its own plane, so the cell reading alone would leave
  up to 2ε. For two descriptions of one curved kind (sphere,
  cylinder, cone, torus) it is the closed-form upper bound on the
  distance between the two surfaces over the ball holding the face
  (`geom_brep::carrier_eq::displacement_over`): centre separation plus
  radius gap for spheres; axis offset plus the tilt levered at the
  ball's reach plus radius gap for cylinders; the apexes' separation
  plus tilt and half-angle gap levered at the reach for cones whose
  axes stand within a right angle (two whose axes do not, opposite
  nappes among them, have none); and for tori the bound that holds at
  every point of both, whatever their axes. Two kinds, a kind with no
  such bound (a spline, a fitted surface), or a face whose cover ball
  does not read, refuse typed (`ClassReading::Unread`, its cause
  `ClassUnread`), offering no tolerance: no ε reads what has no bound.
- **`[topo.one-record.kept]` The kept record** is the first of the
  records that hold the class in the order the act lists them (DESIGN
  `[operations.operators]`): for the Boolean, A's records before B's,
  each side in the order of its pairs, then the runs' records in arena
  order; for a merge, the run's arena-first member's record first; for
  the n-ary fold, member order, each member's records in its face order;
  for a half revolve, the first cap's; for import, the file's order. One
  reading computes it for every
  act (`one_record::mint`, `one_record::mint_across`), in list order,
  stopping at the first record that holds. A record also worn by a face
  outside the class is not preferred: the act moves only the class's
  faces (`[topo.one-record.act]`), so a face outside it keeps that record
  whichever record the class keeps. The copies of a
  cell the Boolean's result holds where two operands' copies meet — the
  lump's region, a seam's edges, a shared point — are the first-written
  side's (`boolean::glue::FIRST_WRITTEN`), and a kept face of the other
  side's record is moved onto it by the act.
- **`[topo.one-record.refusal]` A class no record holds refuses**, the
  input to blame (`one_record::ClassUnheld`): in band where its worst
  cell stands in the band of the record named, definite where it stands
  past it though every link read Zero. Both name the worst cell and the
  face whose record it was read against, the first listed, and carry the
  class's lever: tighten ε, or move the geometry. A class across a
  fold's members names the two members (`NaryRefusal::Class`, its site
  the face in one member's keys and the cell in the other's), as a cut's
  tool fuse does (`ToolFuseRefusal::Class`). Every act offers every
  record the class wears, so whether a class glues does not turn on the
  order its records are listed in. Which link to leave
  unglued would be a guess, so neither keeps the faces apart
  (`MergeCoplanarError::ClassUnheld`; `BooleanError::ClassUnheld`, from
  the Boolean's output merge; `NaryRefusal::Class` for a class across a
  fold's members; `EulerOpError::ClassUnheld`
  at a half revolve; `RevolveError::MergeUndecided` at a partial
  revolve; the Python tag `class_unheld` from a split's finishing merge
  and from import's).
- **`[topo.one-record.act]` One act consumes a token**
  (`Body::one_record`). It re-points exactly the moved faces that still
  wear the other record onto the kept one, each sense restated so its
  material side is unchanged, restates the edges the move strands (an
  edge left between two faces of the kept record rests in its chart,
  whatever pair it named), and certifies every moved boundary at the
  ordinary write gate. No caller
  hands it a record. A face the token does not move keeps its record.
  The reading held every moved cell within ε of the kept record with
  the gate's own instruments (`[topo.one-record.token]`), so a moved
  boundary that does not certify there is a kernel defect, and the
  refusal is typed as one (`MergeCoplanarError::OneRecordUncertified`,
  `BooleanError::OneRecordUncertified`): the two disagreeing, or a
  reading of the edge certificate's on the kept chart the class does not
  take. Those are a collapsed edge's chart arm (`pcurve_map_residual`,
  `|C(t) − S(P(t))|` on the chart the act derives, whose image's
  rounding the class's residual does not hold); a carried edge's new
  pair read again whole (its transversality at the interior samples, a
  tangent edge's touch and orientation, the uniqueness tube, a spline
  carrier's composite); and its reading against the edge's other face,
  which the edge passed before the act. `Body::one_record` lists them
  in the code, and the refusals point there.
- **`[topo.one-record.boolean]` The Boolean.** Its glue door reads each
  pair over its two faces first; those it decides one carrier are the
  decided faces its census starts from (`boolean::glue::GlueCensus`):
  the side read against (the one whose record alone is also worn
  outside the decided faces, else the first-written) and the other
  side's faces, in the operands' keys. It
  then reads each such pair again over the two decided faces and every
  moved face (`carrier_pair::glue_extent`). Where that reading is in
  band or Distinct the pair is not glued, and the stage that meets it
  refuses it with the coincidence decision's own lever; the census and
  the reading are taken again over the pairs that remain until none
  drops. The census and that reading only propose the pair. The output
  stage lowers the pairs to the result's faces through the Boolean's
  face lineage (`ops::GluedClasses::of_result`: the join's divisions
  read through the faces it merged back), never through records. Pairs
  that share a record are one class, and each record of a class moves
  every result face its side's decided face and that face's closure
  left. The class is not acted on there: the output merge reads it with
  every run one of its faces lies in, as one class
  (`[topo.one-record.merge]`), every record it wears offered, the first
  listed that holds kept. Where no
  result face wears a record, it is offered all the same, named by a
  face it moves. A result face the lowering does not reach but which an
  edge joins on its record to one it does is a kernel defect, refused
  (`BooleanError::JoinDesync`), as are two pairs stating two chart
  relations between one class's records.
- **`[topo.one-record.nary]` The n-ary fold decides each class once.**
  Before any fold step, the member faces the judgements' one-carrier
  verdicts pair, each with its closure under same-record adjacency in
  its member, make classes, one per set of member records the verdicts
  link (`nary::one_description_per_class`). Each is read whole across
  the members (`one_record::mint_across`): a member record holds where
  every cell of the class's faces on every other record, each read in
  its own member as it was handed, reads Zero against it, and the kept record is
  chosen as `[topo.one-record.kept]` says. Each member whose faces it
  moves is handed to the fold with them on the kept description, added
  to the member as a record of its own where the member does not wear
  it, and finished again (`one_record::Across::act_on`); a face of the
  member outside the class keeps its record. So every step reads the
  class's faces on bit-identical copies of one description: each step's
  glue and merge still read them and act again, but what they read
  holds by construction, and the description no step moves is the one
  read against every member's own cells. Where two verdicts state two
  chart relations between one class's records it refuses
  (`NaryRefusal::ClassRelationsDisagree`), and a class no member's
  description holds refuses before any step, in every member order.
  Two members with no given verdicts are one step, whose own glue and
  merge read the class; given verdicts (a cut's tool fuse) are read
  before that step as with more members.
- **`[topo.one-record.merge]` The merge is the one home.** A run whose
  links the merge's margins decide one carrier across distinct records
  is the class its reading decides one record, then the surgery
  (`Body::class_token`). A Boolean's output merge is handed its glue's
  classes (`Body::merge_coplanar_faces_glued_unjoined`): a class and
  every run one of its faces lies in are one class, and two faces of
  one glued class continue across an edge as two faces of one record
  do. Every class is read before any act or surgery, on the faces as
  the operands handed them, so no act reads what another left. A run
  its reading refuses refuses the
  merge whole, before either failure regime applies; a
  curved run whose surgery the inventory stops is the act alone, left
  unmerged on one record. A half revolve's two caps across its axis edge
  are the act alone on the verdict the revolve takes there: topo's
  dihedral reading across the edge (`Body::dihedral_across`) decides two
  planes' join smooth and hands back the verdict (`SmoothAcross`), which
  only that reading constructs, and the act consumes it, on the token the
  class reading mints over the two caps, and records the row
  (`Body::one_record_across`). No door on a body re-points faces
  between records from an edge and a face alone.
  The split's flush section and the chord join keep two records of one
  carrier and are filed. Import makes two plane records whose faces read
  as one locus facing one way one record before anything is built
  (`step_import`'s `one_record`): with no body yet there is no token for
  it to consume, so it re-points the file's faces on its own reading of
  them, the file's band's Zero, and restates `[topo.one-record.act]`'s
  rule (each sense restated so its material side is unchanged) rather
  than calling `Body::one_record`. Two records of one cylinder, cone,
  sphere or torus become one by the same act, read where their faces
  are (`step_import`'s `one_record` states how).
- **`[topo.one-record.rest]` At rest no edge's locus reads values.**
  Where an edge rests is read off its sides by key (`rest_locus`): one
  record is its chart, two records are their pair. Two distinct records at rest
  are two surfaces, and a chart description names a record both its
  faces wear.

## Related pages

`docs/DESIGN.md` (`[topology]`, `[determinism]`); `crates/verbs/README.md`
(VERB-SEAT-DESIGN, query doors at topo); `crates/editor-core/CHECKS.md`;
`crates/geom-brep/README.md` (curved geometry, offsets, shelling);
`crates/editor-core/ASSEMBLY.md` (mates and the at-rest door);
`docs/guide/assembly.md`.

## Open

- Inside one body the `EdgeFacePierce` arm (issue 973) refuses typed;
  nothing admits it (C6).
- A tangent line whose crescents are material, inside one result, owes
  two coincident cusp edges, which no op builds yet, a split tangent to
  a hole's wall included
  (`work/tang/a-material-crescent-tangent-line-builds-two-coincident-cusp-edges.md`).
- Sphere, cone and torus cross-description recorded pairs refuse
  `ChartDivergence`.
