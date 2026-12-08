## For Ev

**Recommendation.** "A triangle past a rim's chord" is two defects that share one picture. Fix each where its cause is. `likely`

1. **The point past the chord is the mesher's own** (the torus). The lane takes that point out and triangulates again. It never adds a point for this. Home: the chart arm's fold handling (`TrimmedFace::attempt`), as a second half of the rule you approved on PR 6966, "the lattice keeps clear of the boundary".
2. **The point past the chord is another boundary point of the same face** (the frustum). No lane can mesh that face, because its two rims' chords cross. The chord pass owes the face a boundary that can be triangulated. Home: `chords.rs`, beside its two existing floors.
3. **What neither reaches refuses under its own name.** A fold whose three corners are all boundary points says "this face's chords cross at this δ", names δ as the lever, and is no longer called `FoldedTriangle`.

The one real choice is the shape of 2: a cut where needed, one count for both rims, or refusal only (below). I lean to the cut, `unsure` against one count.

**Terms.**
- *Chord*: the straight segment the mesh puts between two neighbouring points of a boundary circle (a *rim*).
- *Past a chord*: point P is past chord AB when triangle A, B, P is wound against the face by the mesher's one fold test (`validate::folded`). On a flat ring that is "P lies between the chord and its arc".
- *Lattice node*: a point the mesher itself lays inside a face.
- *The walk*: the lane that meshes a cylinder or cone face between two rims from boundary points only.
- *The chart arm*: the lane that lays a lattice and triangulates it with the boundary.
- *Chord pass*: the step that chooses every edge's chord points once, before any face is meshed.

**Premise check.** The statement says neither lane "takes it apart". Three corrections.

- **The frustum cannot be taken apart by any lane.** The P1 body's large rim is a 9-gon and its small rim an 8-gon, and they cross: the small rim's point at 225° is outside the large rim's chord 200°→240°, between that chord's ends (computed in the cone's flat unrolling, which does not stretch it). A boundary that crosses itself has no triangulation wound one way, with or without added points. So the walk is not missing a cure. The chart arm would refuse the face too, as `Triangulation`, because it refuses crossing boundary sides (`constrain_boundary`; read, not run). The cause is upstream: each rim's count comes from its own circle (9 at radius 1, 8 at 0.95, at δ 0.0728; computed, agrees with the row), and nothing relates the two rims of one face.
- **The torus's cure cannot converge at any budget.** The cure adds the folded triangle's centre. On the torus's inner half a point nearer the rim and nearer the chord's middle is further past the chord, so the new point is past whenever the old one was (computed; the traces show it as 18 and 31 rounds walking onto the rim). `FoldedTriangle`'s own doc names this case and promises this cure for it. The cure has only ever worked on a different fold, the edge-on triangle beside a pole or apex: all 12 faces that take a fold round in the fast set are sphere and cone faces (read, trace 4).
- **The torus node is not an accident of that box.** The lattice counts its columns over the face's whole width in azimuth, which on a torus cut by a plane is wider than its rims' (the cut reaches further round at the tube's inner equator). So columns fall anywhere against the rim's chord points. Computed for the traced body (tube 0.1, plane at 0.85): 7 columns of 45.9° against 6 chords of 49.4°, the nearest column 1.7° from a chord's middle, which is the trace's number.

**What the code is missing.** One idea: the face the mesher fills is the one its chords bound, not the one its chart draws. The chart draws a rim as its arc. The mesh has the chord, and the sliver of surface between the two is not something the triangles can cover. The cone's chart arm already has this, since its plane draws the chord straight (read). The torus, sphere and cylinder arms and the walk do not.

**Rule 1, the lane's own point.** A folded triangle with a boundary chord as a side and a lane-placed point as its third corner: the point is removed and the face rebuilt.
- Makes true: a lattice node is kept only inside the face its chords bound. The rounds are bounded by the number of nodes, so this cure needs no budget.
- Leaves possible: after removals a chord may be joined straight to a boundary point past it, which is case 2 or 3.
- Consequence: the traced torus (tube 0.1, plane 0.85) loses the 12 nodes of two rows and meshes from the middle row, whose nodes are inside every chord (0.900 against 0.909; computed, not run). A face that meshes today with no fold round is untouched, because the rule acts only on a fold (sure, by construction).
- Reversible: yes, it is inside one lane.
- Not taken: deciding it before the first triangulation, which needs a rule for which chords a node "stands beside" that the triangulation answers for free. Raising the clearance to 1/2 does not reach it: the sliver is as deep as the rim's sag, here a whole row (computed).
- Not taken: loosening the fold test. The torus triangle faces away from the surface only at its two rim corners (−0.14) and towards it at the third (+0.79), and the mesh it makes is closed. But a vertex where a triangle faces away is what `[mesh.winding]` promises against, and the same test is right about the frustum.

**Rule 2, the boundary: three shapes.**
- **(a) Cut where needed (lean).** In the chord pass: where the walk's own triangle on a chord would fold with a boundary point as its third corner, the chord takes a point at that point's azimuth, repeated until none does. Every walked face gets a boundary the walk can mesh, and the mesh is as coarse as today everywhere else. Leaves: chords of uneven width on that rim, and the walked cylinder's quarter-turn limit stands.
- **(b) One count.** A walked face's two rims always carry the same azimuths (the larger count; a vertex on one rim puts a point on the other). Every walked quad is then flat, no walked triangle folds under half a turn (computed), and the walk becomes a plain zip. The walked cylinder's quarter-turn width disappears; that is the width PR 8752 names as holding N at 5, so (b) changes that question's input. Cost: a rim takes the finest count of any rim joined to it through walked faces, so a taper's small end is chorded as its large end. The cone's sizing already does that at fine δ, and `a-small-rim-inherits-its-cones-column-count` is the open complaint about it.
- **(c) Refusal only.** Item 3 alone. True and stated, but an everyday chamfer still refuses at some δ.
- Not on the list: a fixed width limit on rim chords. The chord that is safe at any alignment narrows without bound as the face thins (5° for a face 0.1% of its radius wide; computed), against "as coarse as possible".

**Worked example: the P1 frustum at δ 0.0728.** Rims at radius 1 (9 chords of 40°) and 0.95 (8 of 45°). The large chord 200°→240° passes 0.9397 from the axis at its middle. The small rim's point at 225° is at 0.95·cos 5° = 0.946, past it. That is the flat-ring figure; the cone's own test adds a small term for its height and agrees. Three large chords fold this way, with small-rim points at 135°, 180° and 225° (computed). Under (a) the large rim gains those three points, and each small-rim point then sits at a chord's end, where it cannot be past. Under (b) both rims take 9.

**Ratified text I would change.**
- `crates/mesh/README.md` `[mesh.sizing]`, "The lattice keeps clear of the boundary" (PR 6966). You approved the rule after three rounds of questions; your own words there are on the constant ("1/4 or something now with a plan for 1/2 later"). Add: a lane's point that the triangulation joins to a boundary chord it stands past is taken out. This extends the rule and changes nothing you decided.
- The same clause's rim-chord rule: add the floor of (a) or (b).
- The `MAX_FOLD_ROUNDS` line stays, for the pole fold only.
- Not ratified, changed with the code: `FoldedTriangle`'s doc and `trimmed.rs`'s "gets a point inside it", which promise a cure that cannot work for the case they name.

**Confidence.**
- Two defects, two homes: `likely`.
- The frustum has no triangulation: `sure` for a flat ring, `likely` on the cone.
- The torus cure cannot converge: `sure`.
- Rule 1 meshes the traced torus cells: `likely`, unmeasured.
- (a) over (b): `unsure`.
- A flat shoulder ring of the same radii refuses today for the same reason: `likely`, unmeasured.

## For the orchestrator

**This is a question for Ev.** Rule 1 and the floor each add a sentence to a clause Ev approved (PR 6966, commit `52412933060`, fork-log row for `a-lattice-point-within-rounding-of-a-trim-chord-point...`). The (a)/(b) choice moves the input to PR 8752.

**How I know what I say.** I ran nothing.
- Read: the three rows and traces, `crates/mesh/README.md`, `trimmed.rs` (module docs, `walkable`, `walk_face`, `attempt`, `inside_point`, `mid_cure`, `constrain_boundary`, `lattice_candidates`), `ruled_walk.rs`, `validate::folded`, the docs of `join.rs` and `chords.rs`, the neighbouring rows.
- Computed by hand: every number marked so above.
- Assumed: spade's `try_add_constraint` returns empty on a crossing constraint, as `planar.rs`'s comment says.

**Corrections to the brief.**
- "Neither gets past it" treats both as a lane's missing cure. The frustum's is not a lane's (above).
- ρ·cos φ > R·cos(w/2) is the fold read at a rim whose surface normal is axial (a torus's top or bottom circle, a flat ring). On the frustum the read gives: fold when (r₂ − r₁)(r₁·cos φ − r₂·cos(w/2)) ≥ h²·cos(w/2). That reproduces the row's 37.1°, and says a small-rim point folds within 7.6° of the P1 chord's middle.
- The frustum row's "not measured: whether the chart lane would mesh the face": predicted no, it refuses `Triangulation`.

**Measure before building.**
- A flat shoulder ring, for example a profile stepping from radius 1 to 0.95 at one height, at a δ where the rims take 8 and 9 chords (about 0.0728). Predicted: the planar lane refuses `Triangulation`, whose comment calls it "corrupt input geometry", which would be untrue. If so, the floor's scope is every face whose lane lays no point of its own (the walk and the planar lane), and the P1 is wider than cones.
- Rule 1 on the traced cells (N = 8: tube 0.1 at c 0.55, 0.8, 0.85; tube 0.05 at 0.85; N = 5: tube 0.25 at c 0.5), on the 12 faces that take fold rounds, and on the 72-cell pole map. The rule is stated by what the point is, not by surface, so it reaches pole folds that stand on a boundary chord. Whether removal converges where the centre did, or mends the nine red cells, is unknown. I would keep the centre for folds with no boundary side until measured.
- For (a): the cuts made over the suites. Zero are expected on bodies that mesh today.

**A discrepancy I could not resolve.** My column model reproduces both N = 8 offsets (1.7° at c 0.85, about 23° at c 0.5). For the N = 5 cell (tube 0.25, c 0.5) it gives a face window from 48.2° and 4 columns of 65.9°, so 14.1° off the outer chords' middles, where trace 6 reports 25.2°. 25.2° fits a window from 70.4°. Either that body is not what I take it for or `repeat_columns` moves the count. The N = 5 claim for rule 1 rests on it.

**Neighbouring rows.**
- `the-sphere-arm-triangulates-in-one-affine-image-of-its-chart`: a different cause (the plane near a pole) with the same failed cure shape. Not merged into this.
- `a-thin-torus-less-a-corner-brick...`: its traced triangles face away at all three corners (−0.7 to −0.98). A rim-chord fold on a torus is mixed (rim corners negative, third positive). Likely not this class.
- `a-side-the-join-could-split...`: the join's own split point, with no chord involved. Not this.
- `the-boundary-clearance-goes-to-half-a-step...`: unaffected, and 1/2 does not cure this.

**Off the question.**
- A torus tube far thinner than its rim's sag: after rule 1 the two rims join directly, the quad is vertical and the rim's normal axial, so the read is a tie and a fold by rule. It would refuse under item 3's name. That belongs with `a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it`.
- `trimmed.rs`'s module doc says candidate "indices only grow". Rule 1 ends that.
- (a) makes the chord pass read which faces are walked. It already reads `routes` and `FaceLattice::of`, so this is no new kind of dependence.
- Rule 1 has a build choice I did not settle: whether removal rounds share `MAX_FOLD_ROUNDS` or run on the node count alone.
