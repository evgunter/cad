# Designer B report: a loft seam that turns from convex to concave

## Recommendation

**The body is a legal solid and should build; the seam becomes two edges with a vertex at the point where the two walls are tangent.** Confidence: likely.

The rule behind it: *how two faces meet along an edge (convex crease, concave crease, or smooth) is a fact of the whole edge, so where that fact changes along a curve the two faces share, the curve is more than one edge.* A mixed edge stays illegal at rest, exactly as Ev ruled on PR 4907. What changes is that the door stops building one.

Reasons, in order of weight:

- **The solid is well formed.** It is manifold, embedded, and every point of its boundary has a definite inside. Nothing in DESIGN gives a reason to refuse it other than "not built yet".
- **Ev's ruling anticipated this.** PR 4907, decision 2, in Ev's words: "making them illegal and then if they come up later investigating then how to handle this case better/provide the user with the proper recourse sounds good". At that time no construction reached one. Now ordinary lofts do.
- **Every reader keeps its one-class-per-edge contract.** The readers of an edge's sign are the blends (remove or add material), the "convex edges" selectors (`editor-core/src/names/select.rs`), the self-intersection certificate (`topo/src/injective.rs`), the vertex-sector code (`boolean/vtxfac.rs`, `tied_vertex.rs`) and `clearance.rs`. All go through `topo::EdgeClass`, which has no mixed variant and needs none under this answer.
- **The two pieces are already legal edges.** The ratified contact text (geom-brep README, C7) says "An edge's ends are its vertices, and not part of it", and that a crease whose faces close toward an end is still a crease if the first non-zero order has its sign. A simple sign change is exactly that, read at order one. The means exist as `CreaseCloses`.

A refusal at the loft door with a reason of its own is the right behaviour until the split is built, and for the seams the split cannot yet locate. That is sequencing, not a second design.

## Premise check

1. **It is not specific to struts or to lofts.** The row's witnesses include rims around an interior section (the bent tube at −0.54 → 0 → +0.54, and the elbow rim with two sign changes on one edge) and station sweeps. The subject is any curve that two walls share by construction and along which they become tangent at an isolated point.
2. **It cannot arise from a generic Boolean** (likely). Where two surfaces cross transversally and become tangent at a point, the intersection curve is singular there, a branch crossing that already has a vertex (Steinmetz). A regular curve with an isolated tangent point exists only where both surfaces contain it by construction. So the rule is exercised by sweep and loft doors and by what inherits their edges (offset, shell, Boolean operands).
3. **For a strut between a smooth joint and a corner, the turn has a closed form** (sure of the algebra; assumes the wall is the interpolation of corresponding points, as PR 10406 question 1 proposes, held).
   - Notation: `T0` is the derivative at the smooth joint with speed `a0`; `A1`, `B1` are the corner's incoming and outgoing derivatives; `d` is the strut direction.
   - The signed sine is proportional to `v·[(1−v)·a0·c + v·q]`, with `c = det[T0, B1−A1, d]` and `q = det[A1, B1, d]`.
   - It changes sign once, at `v* = a0·c/(a0·c − q)`, exactly when `c` and `q` have opposite signs.
   - `c` has `q`'s sign whenever the smooth point's tangent lies inside the corner's fan of tangents. So **a seam turns only where a strut joins points that do not face the same way**: it is the fingerprint of a twisted correspondence.
4. **`wrap` never produces one between two sections** (sure): the body is the sections' convex hull, so it has no concave edge. Three-section rims under `wrap` I did not check. The "ordinary shapes" meet this today because `in_order` is the only match built. That lowers the urgency and does not change the answer: `in_order` and `struts` are ratified matches, and Ev was shown twisted `in_order` walls as legitimate.
5. **The message defect is separate and is not a fork.** `MixedDihedral` renders no edge, prints once per edge with no way to tell them apart, and its advice cannot be acted on. Under any answer the loft owes a sentence naming the strut or rim, the section pair and where along it the turn falls. Do it without Ev.

## Worked example

The row's second case: a 40 × 30 rectangle to a circle of radius 8 in four arcs, `in_order`, rectangle started at the (−20, −15) corner (assumed).

- **Circle at phase 0.** Strut 0 joins that corner (tangents (0,−1) in, (1,0) out) to the circle point (8, 0), tangent (0,1). Then `c = −40` and `q = +1200`: opposite signs, so the seam is concave near the circle and convex near the rectangle. With the arc's end speed taken as about √2·r (unverified), `v*` is about 0.27 from the circle. The body is twisted by 135°.
- **Circle at phase −135°.** The circle point's tangent lies inside the corner's fan, `c > 0`, the seam is convex throughout, and it builds. This matches the row.
- **Today:** phase 0 builds and is then refused with four copies of one sentence.
- **Proposed:** it builds. Each of the four struts is two edges, concave then convex, meeting at a vertex about a quarter of the way up. The result records which seams turn, so the Loft tool can show the twist before Commit.

## The answers as final states

**A. Split at the tangent point (recommended).**
- *Makes true:* every solid a match defines builds; every edge has one class; "convex edges" selects the convex piece.
- *Blends:* a fillet of one piece ends at a vertex where its edge runs on into an unrequested one, which is today's typed `UnbuiltEnd::RunOut`. A band tapering to nothing at a flat point is the natural later arm.
- *Topology changes with the parameters.* As the author turns a section past the fan's edge, a strut becomes two edges and a reference to it meets a split. That is inherent to the shape, and the lineage a Boolean's split already uses carries it.
- *The threshold sits at generic values* (likely). A strut from a corner to a point on a parallel side gives `c > 0`, not zero, so it meets the rule that no structure decision breaks where documents sit.
- *Still refused, typed:* a turn within the band of an end vertex (a sliver piece); a stretch that stays flat between the ends without a located isolated zero; a seam stated in one wall only, with no shared row to read. Each names its seam.
- *Reversible:* yes. Dropping the split returns to B.

**B. The door refuses before the build, naming the seam.**
- *Makes true:* nothing with a turning seam exists; the message can be exact (item 3 gives the phase that cures a two-section case).
- *Leaves impossible what should be possible:* a valid solid of a ratified match; a degree-1 sweep through a bend, where no match is at fault and no edit of the sections cures it.
- *Why it lost:* it is a refusal standing for missing work. Its real merit is that a turning seam usually marks a twist the author did not mean. That belongs to the tool that shows the match before Commit (PR 9154, question 3), and the kernel "never chooses" a match, so it should not veto one for being ugly.
- Coherent as today's means, and the fallback if Ev wants no kernel-placed vertex.

**C. A mixed edge becomes legal, its class a function along it.**
- Every reader above gains a case; a fillet request and a selector cannot address "the convex part"; the turn point is a vertex in everything but identity.
- It reverses PR 4907 decision 2 and the C7 sentence. Lost: sure.

**D. Change the walls so no seam turns.**
- The wall between given struts is the interpolation of corresponding points. A wall with no turn is a different correspondence, which is the author's to write, so this is B under another name. Lost: sure.
- LATHE's PR 10406 does remove one witness (the refined-arc sub-walls, question 2 decided yes) and the kindred row `a-loft-creases-at-a-smooth-joint-whose-tangent-turns-between-its-sections`. Those are defects of how a section is written. A corner twisted against a smooth point is a property of the shape and survives.

## Ratified text I would change (needs Ev)

- **DESIGN `[topology.conventions]`, "Maximal faces and maximal edges" and "A cut on a face".** Today the kernel adds a cut only on a face, "where a reader would otherwise meet a break inside a face". Extend the same principle to edges: *an edge is a maximal stretch of a shared curve along which its faces meet one way; where that changes, a vertex stands, and the join never removes it.* Today's means: the door that states the shared row places it.
- **`crates/topo/README.md`, "Edges at rest are maximal".** A vertex is joinable only if the edge it would make has one class.
- **`crates/geom-brep/README.md`, C7.** "A stretch within the band that lies between the ends is refused as mixed" stays true of an edge at rest. Add that the one contact reader reports where the class turns, and the constructing door cuts there.
- **Provenance.** The C7 wording comes from an agent's README condensation (`a94b23380`). Ev's own decision is PR 4907's, quoted above. This answer keeps that decision and carries out its second half.
- **Nothing in PR 9154 changes.** The match is still written, and the kernel still never chooses.

## What the build would rest on (for the orchestrator)

- **One reader locates the turn.** C7 requires one reader of the class over the whole edge. For a shared row of spline charts it already expands the sine as a B-spline along the row and reports the stretch where it turns (`ssi::RowCrossing::Turns`, `MixedStations::Turn { from, to, sign }`). The split asks that reader for the stretches and places a vertex in each. I read this and did not run it: likely.
- **The row's worry about an unbuilt drift bound** (`a-spline-faces-smooth-edge-walk-carries-no-drift-bound`) applies to seams read by stations, not to shared rows. Those refuse typed until it lands.
- **The vertex's place is geometry, not a choice.** It is a root, so it follows the model's variables. It is named for its seam and its order along it, not conventionally like a closed edge's vertex. An implementer should check that it is carried at every scalar lane and not fixed at `f64`.
- **A touch without a sign change** (convex, flat at one point, convex) falls under the same rule: the flat point is not a crease point, so it is not interior to a crease edge. Its location is less robust, so I would let it refuse typed until a case arrives.
- **The loft result should record its turning seams**, beside `Lofted::one_wall_junctions`, so the Loft tool can show a twist and prefer a fill with none. That is UX work for `the-loft-tool-has-no-row-for-the-match`.

## Not checked, and assumptions

- That `topo::injective`, `vtxfac` and tier 3's vertex checks accept a valence-2 vertex whose two creases close toward it from opposite signs. Smooth valence-2 vertices exist today (authored cuts on a closed loop) and closing creases exist, but I did not find this combination built. This is the claim most worth a kernel probe before the PR.
- That the two person-met refusals are struts. The row says this is an inference. Item 3 predicts it for the two-section case, under my assumed start corner.
- I ran no cargo and no numeric probe; item 3 is hand algebra on the point-interpolated wall. Under today's weight-averaged wall the coefficients differ, but the structure (a product with a root at the smooth end) should hold: unsure.
- The row's line references into the test files were not re-verified.

## Off the question

- The elbow witness has two sign changes on one edge, so "the seam splits at its sign change" in the row should read "at each".
- `MixedStations::is_first_order` promises a recourse that "the geometry can be moved to settle". For a loft seam the lever is the match, which the generic `WEDGE.lever` sentence cannot say. That belongs in the loft's own refusal, in LOFTMATCH.

