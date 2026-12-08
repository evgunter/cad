**Hold your answer on the first addition (2026-12-08, 02:53Z).** A measurement that came in after this opened disagrees with it as worded. On the traced thin torus, taking out only a point joined to a boundary *chord* leaves four folds (a node joined to a rim point and a point of the box's section curve, which share no chord), and the face does not mesh; taking out the mesher's point of any folded triangle with two boundary corners does mesh it. Both designers have the measurement and are being asked what the rule should say. The second addition (the chord pass) measured as computed: the frustum with its large rim split by hand at the three points meshes closed. I will rewrite this note when they answer.

---

**One thing to decide, in the diff: two additions to `[mesh.sizing]` in `crates/mesh/README.md`, one under each of two bullets you approved ("Rim chords use the face's grid step", your S29 review; "The lattice keeps clear of the boundary", your PR 6966). Two designers weighed it over six rounds and recommend the same text. Nothing here merges until you answer.**

This is the cure PR 8752 said would come separately: the fold that has to be mended before N can come down.

**The defect.** The mesh draws a boundary circle (a rim) as straight chords. The sliver of a face between a chord and its arc is that chord's *lens*: the face's chart counts it inside the face, and the mesh's boundary leaves it outside. A point in a lens, joined to its chord, makes a triangle wound into the face, which `[mesh.winding]` refuses. Nothing in the mesher knows the lens today. It shows when a chord's sag reaches across the face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ.

**Is this the right cure?** Recommended: yes, both additions.

1. **A point the mesher placed stands in a lens** (a thin torus less a box). It is taken out for good and the face is triangulated again; no point is added. Today's cure adds the folded triangle's centre, which lies in the same lens nearer the rim, so it cannot succeed at any budget (measured: 18 and 31 rounds walking onto the rim). A face that meshes today is untouched, because the rule acts only on a fold.
2. **Another boundary point of the same face stands in a lens** (a shallow frustum: its rims are chorded separately, in 9 and 8 pieces, and cross). No lane can mesh a boundary that crosses itself. The step that picks every edge's points, before any face is meshed, cuts that chord at the offending point. This is stated for plane, cylinder and cone faces, whichever lane meshes them: those unroll flat, so there "a boundary point past a chord" means exactly that the boundary crosses itself.
3. **A triangle of boundary points alone that is still wound into its face** (a tube thinner than its rim's sag) refuses at once under its own name, saying the chords are the cause and δ is the lever. The centre cure stays only for folds beside a sphere's pole.

**What you would see.** Rims change only where a point stands past a chord. On the measured frustum at δ 0.0728 the large rim goes from 9 chords to 12, uneven (15° to 40°), and the small rim keeps its 8; a rim with no point past a chord is left as it is. PR 8752's clause is unchanged (the walked cylinder's quarter turn still binds), and so are the clearance box and its planned move to 1/2, which would not reach a lens.

**Measured** (the traces are in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`):
- The frustum folds at three chords, as computed. A flat shoulder ring of the same radii refuses on the planar lane at the same δ, under a crossing-boundary error that calls a valid body corrupt. So the defect is not the cone's alone, and it is narrow: 3 δ of 42 on that ring.
- On the torus face that refuses at N = 5, two nodes stand past a chord.

**Still being measured**, none of it able to change the text: the frustum with its large rim split by hand at the three points (expected to mesh closed); the torus faces with the nodes that stand past a chord left out (expected to mesh; PR 8752's "5 is expected" waits on the N = 5 one); and one read of the fold test across a thick tube. I will add what they find here.

**Not chosen**, each by both designers:
- *Keep such points from being laid in the first place*, the way the clearance works. One designer began here. The test it needs also flags points across a thick tube, and it moves meshes that are fine today.
- *Cut on every surface.* One designer began here. On a torus a far rim's point reads past a chord at any tube thickness, which is no crossing.
- *One chord count for both rims of a face.* It chords a taper's small end as its large end, and removes the width PR 8752 rests on.
- *A finer even count.* 71 chords for a face a thousandth of its radius wide, where a cut adds one to three points.
- *Refuse only.* True, but an everyday chamfer still refuses at some δ.

**After your answer.** The unit that builds it stacks on this branch and the two merge together, so the README does not say what the code does not yet do. What is left to the code: the new refusal's name, the budget of the removal rounds, and how a point a hair from a chord's end is decided. The rows are `work/tesslane/a-shallow-frustum-walks-into-a-fold.md` (P1) and `work/tesslane/a-thin-torus-less-a-box-folds-past-its-rim-chord.md` (P2).


<details><summary>Designer A, for Ev, as written (first report, then each round's reply)</summary>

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

**After round 1 (shown B's first report):**

**Decision asked.** Two sentences added to `[mesh.sizing]`, and one choice between designers on each.

**The defect, in one idea.** The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of the face between a chord and its arc is the chord's *lens*. The face's chart counts the lens as inside the face; the mesh's boundary puts it outside. A point in a chord's lens, joined to that chord, makes a triangle wound against the face. It happens when a chord's sag reaches across the face: a small chamfer or step, a thin tube, at a coarse δ. Nothing in the mesher represents the lens today. Both designers agree on this.

**What is agreed.**
- **The frustum is not a lane's defect.** Its two rims are chorded separately (9 and 8 chords), and a small-rim point lands in a large-rim chord's lens. That boundary has no outward triangulation by any lane (computed). The chord pass has to change.
- **The torus's cure cannot work.** A lattice node sits in a rim chord's lens. The cure adds the folded triangle's centre, which is in the same lens, nearer the rim (computed; the traces show 18 and 31 rounds). The node has to go, not gain a neighbour.
- **A fold of boundary points alone refuses at once**, under its own name, saying the chords are the cause and δ is the lever.
- **The centre cure stays** only for folds with no boundary chord (beside a sphere's pole).

**Recommendation.** `likely` on both.
1. **The lane's own point: after a fold.** A lane point that the triangulation joins to a chord it stands past is taken out, and the face is triangulated again.
2. **The chord pass: a cut where needed, on walked faces.** (The *walk* meshes a cylinder or cone face between two rims from boundary points only.) Where the walk's triangle on a rim chord would be wound against the face, that chord takes a point at the offending point's azimuth; repeat until none.

**Choice 1: the node is dropped before the first triangulation, or after a fold?**
- *Before* (the other designer): a node is not laid in a lens. One pass and no rebuild, the way the clearance works. It needs a definition of "in a lens" for a node the triangulation has not yet joined to anything. The test proposed, the fold read on (chord, node under the chord's span), reads a point across a thick tube as past the far rim's chord (computed). It also drops nodes from faces that mesh today.
- *After* (mine): the triangulation says which chord and which point. A face that meshes today is untouched. It costs rebuild rounds, at most one per lattice row the lens covers.
- I would take *before* if the lens is defined as the piece of surface joined to its chord and that picks the same nodes as today's folds.

**Choice 2: how the chord pass refines.**
- *A cut* (mine): bounded and certain to end. Chords come out uneven. On the P1 frustum the large rim goes from 9 chords to 12, of 15° to 40°; the small rim keeps 8.
- *A finer count* (the other designer): even chords, 10 and 8 on that body. A very thin face with misaligned rim vertices needs many (71 for a face 0.1% of its radius wide; computed), and whether it always ends is open.
- *One count for both rims of a walked face*: every walked quad is flat and the walk's quarter-turn limit goes, which changes PR 8752's input. A taper's small rim is chorded as its large one.
- The other designer reads every face; I read walked faces, and a flat ring if it is measured to refuse the same way. On a face with a lattice, "a boundary point past a chord" is true of every tube's opposite rims and means nothing there (computed).

**What changes on the page.** "Rim chords use the face's grid step" (your review, S29) and "The lattice keeps clear of the boundary" (your PR 6966) each gain a sentence or two. The clearance box and its move to 1/2 are untouched; 1/2 does not reach a lens, which is as deep as the rim's sag.

**Confidence.** The shared diagnosis: `sure` for the torus cure, `likely` for the frustum. After over before: `likely`. A cut over a count: `unsure`. That either makes N = 5 reachable: `likely`, one measurement outstanding.

**After round 2 (shown B's round 1 reply):**

**Decision asked.** Two sentences added to `[mesh.sizing]`, one under each of two bullets you approved, and one choice on the first.

**The defect.** The mesh draws a boundary circle (a *rim*) as straight *chords*. A point is *past a chord* when the triangle made of the chord and the point faces into the surface, by the mesher's one fold test. On a flat ring that means the point lies between the chord and its arc. That sliver is inside the face as the face's chart draws it and outside the face as the mesh bounds it, and nothing in the mesher knows it. A triangle folds over a rim's chord from one of two causes.

**Agreed by both designers.** `likely`
1. **The point past the chord is one the mesher placed** (the thin torus). It is taken out, never placed again, and the face is triangulated again. No point is added. Today's cure adds the folded triangle's centre, which is past the same chord and nearer the rim, so it cannot succeed at any budget (computed, `sure`; the traces show 18 and 31 rounds).
2. **The point past the chord is another boundary point of the same face** (the shallow frustum). No lane can mesh that boundary: its rims, chorded separately in 9 and 8 pieces, cross (computed). The chord pass, which picks every edge's points before any face is meshed, cuts the chord at that point's azimuth. The point then sits at a chord's end and cannot fold.
3. **A fold of boundary points alone, if one is still met, refuses at once under its own name**: this face's chords cross at this δ, and δ is the lever. It is no longer called `FoldedTriangle`.
4. The centre cure stays only for a fold with no boundary chord (beside a sphere's pole).
5. PR 8752's question is unchanged. The walked cylinder's quarter turn still binds. Its "5 is expected" waits on item 1 being measured on the N = 5 torus.

**What it does to meshes.**
- A face that meshes today with no fold is untouched by item 1 (`sure`, by construction).
- Item 2 changes a rim only where a boundary point is past one of its chords. On the P1 frustum at δ 0.0728 the large rim gains points at 135°, 180° and 225° (12 uneven chords); the small rim keeps 8.
- A point the error correction wanted, taken out under item 1, leaves its face refused as over δ. That is a true, existing refusal.
- Between two rims of one axis the cuts end in one or two rounds. Where two curved edges meet tangentially they may not; that case gets a budget and item 3's refusal.

**The one choice: which faces the chord pass reads.**
- **Plane, cylinder and cone faces (my lean, `likely`).** These unroll flat, so "a boundary point past a chord" means the boundary crosses itself, and no lane can mesh it. It covers the frustum, a flat shoulder ring and a cone face on any lane. On a torus or sphere a thin face whose rims end joined directly refuses under item 3.
- **Every face (the other designer).** One rule with no list of surfaces, and it reaches thin torus and sphere faces before they refuse. But on a torus's inner half a bottom-rim point reads past a top-rim chord at any tube thickness (computed; being measured). So this cuts the rims of thick tubes that mesh today, where no triangle joins those points.
- If the measurement shows that read is not a fold, I take "every face".

**Text this changes (yours to approve).**
- Rim chords: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords, by the one fold read with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- The lattice keeps clear: "A point the lane places stands inside the face its chords bound. Where the triangulation joins such a point to a boundary chord it stands past, the point is taken out, not placed again, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant."
- The clearance box and its planned move to 1/2 are untouched. 1/2 does not reach this: the sliver is as deep as the rim's sag.

**Confidence.**
- Two causes, two homes: `likely`.
- The frustum has no outward triangulation: `sure` for a flat ring, `likely` on the cone.
- Item 1 meshes the traced torus bodies: `likely`; one cell is being measured.
- The scope: `likely`, resting on the one read above.

**After round 3 (shown B's round 2 reply and the measurements):**

**Decision asked.** Two additions to `[mesh.sizing]`, one under each of two bullets you approved, and one choice on the first.

**The defect.** The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of the face between a chord and its arc is that chord's *lens*. The face's chart counts the lens as inside the face; the mesh's boundary leaves it outside. A point is *past a chord* when the triangle of the chord and the point faces into the surface, by the mesher's one fold test. A point in a lens, joined to its chord, is past it. It happens when a chord's sag reaches across the face: a small chamfer or step on a turned part, a thin tube, at a coarse δ. Nothing in the mesher represents the lens today.

**Agreed by both designers.** `likely`
1. **The point past the chord is one the mesher placed** (the thin torus). It is taken out and the face triangulated again. No point is added. Today's cure adds the folded triangle's centre, which is in the same lens nearer the rim, so it cannot succeed at any budget (computed, `sure`; measured as 18 and 31 rounds). A face that meshes today is untouched (`sure`).
2. **The point past the chord is another boundary point of the same face** (the shallow frustum). Its rims are chorded separately, in 9 and 8 pieces, and they cross. No lane can mesh that boundary. The chord pass, which picks every edge's points before any face is meshed, cuts the chord at the offending point's azimuth. The point then sits at a chord's end and cannot fold.
3. **A fold of boundary points alone, if one is still met, refuses at once under its own name**: the chords are the cause and δ is the lever. That covers a tube thinner than its rim's sag.
4. The centre cure stays only for folds with no boundary chord (beside a sphere's pole).
5. PR 8752's clause is unchanged; the walked cylinder's quarter turn still binds.

**Measured since the first report.**
- A flat shoulder ring between radii 0.95 and 1 refuses on the planar lane at the same δ, as `Triangulation`. So the defect is not the cone's alone.
- It is narrow: 3 δ of 42 on that ring, and only when the large rim has 9 chords or fewer.
- On the frustum at δ 0.0728 three chords fold. The cut gives the large rim 12 uneven chords (15° to 40°); the small rim keeps 8.

**The one choice: how the chord pass's rule is stated.**
- **On the face's boundary points, for plane, cylinder and cone faces (my lean, `likely`).** Those faces unroll flat, so "a boundary point past a chord" means the boundary crosses itself, whichever lane meshes the face. It covers the frustum, the flat ring, a chamfer with a slot or hole through it (which today would refuse as the ring does), a small rim chorded finer than its large one, and a small hole sitting inside a large edge's lens.
- **On the triangles the walk will write, for walked faces, plus "a planar face's chorded loops do not cross" (the other designer, as of the last round).** It reads exactly what one lane will produce and never cuts where that lane would not fold. It leaves a cone face with a hole refused. As worded it misses the case where the small rim is the finer one (the fold is then in the next triangle over). On a plane it states what must hold without saying where to cut.
- Neither reads torus or sphere faces. There a bottom-rim point reads past a top-rim chord at any tube thickness (computed by both; being measured), which is no crossing.

**Text this changes (yours to approve).**
- Rim chords: "On a plane, cylinder or cone face no boundary point stands past a chord of the same face: the triangle of the chord and the point is not wound against the face, by the one fold read. Such a face unrolls flat, so a point past a chord, its foot strictly inside the chord, is a boundary that crosses itself in its face, and no triangulation of it is wound outward. There the chord takes a point at that foot, until none does. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- The lattice keeps clear: "The surface between a boundary chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's. A point the lane placed that the triangulation joins to a chord it stands past is taken out for good, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."
- The clearance box and its move to 1/2 are untouched. 1/2 does not reach a lens, which is as deep as the rim's sag.

**Confidence.**
- Two causes, two homes: `likely`.
- No lane can mesh the frustum's boundary: `sure` for the flat ring (now measured), `likely` on the cone.
- Item 1 mends the traced torus cells and the N = 5 face: `likely`; the lane is running one cell.
- The statement by surface over the statement by lane: `likely`.

**After round 4 (shown B's round 3 reply):**

**Decision asked.** Approve an addition under each of two `[mesh.sizing]` bullets you approved earlier. Both designers recommend the same answer. `likely`

**The defect.**
- The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of the face between a chord and its arc is that chord's *lens*.
- The face's chart counts the lens as inside the face. The mesh's boundary leaves it outside. Nothing in the mesher knows this.
- A point is *past a chord* when the triangle of the chord and the point faces into the surface, by the mesher's one fold test. A point in a lens, joined to its chord, is past it, and `[mesh.winding]` refuses the triangle.
- It shows up when a chord's sag reaches across a face: a small chamfer or step on a turned part, a thin tube, at a coarse δ.

**What to do.**
1. **A point the mesher placed that its triangulation joins to a chord it stands past** (the thin torus) is taken out for good, and the face is triangulated again. No point is added.
2. **A boundary point past a chord of the same face, on a plane, cylinder or cone face** (the shallow frustum): the chord pass, which picks every edge's points before any face is meshed, cuts that chord at the point's azimuth. The point then sits at a chord's end and cannot fold.
3. **A triangle of boundary points alone that still faces inward** refuses at once under its own name, with the chords as the cause and δ as the lever. It is no longer called `FoldedTriangle`. A tube thinner than its rim's sag is the case.
4. **The centre cure stays** only for a fold with no boundary chord (beside a sphere's pole).

**Why these, and not a cure inside a lane.**
- On the frustum the two rims are chorded separately, in 9 and 8 pieces, and they cross. A plane, cylinder or cone unrolls flat without stretching, and a boundary that crosses itself there has no triangulation wound one way. No lane can mesh it.
- On the torus today's cure adds the folded triangle's centre. That centre is in the same lens, nearer the rim, so it cannot succeed at any budget (computed, `sure`).

**What it does to meshes.**
- A face that meshes today with no fold is untouched by item 1 (`sure`, by construction).
- Item 2 changes a rim only where a boundary point is past one of its chords. On the measured frustum at δ 0.0728 the large rim gains points at 135°, 180° and 225°: 9 chords become 12, of 15° to 40°. The small rim keeps 8.
- A point the error correction wanted, taken out under item 1, leaves its face refused as over δ. That refusal exists today and is true.
- PR 8752's clause is unchanged: the walked cylinder's quarter turn still binds.
- The clearance box and its move to 1/2 are untouched. 1/2 would not reach a lens, which is as deep as the rim's sag.
- Both are added sentences and can be reversed.

**Measured.**
- The frustum refuses on the walk. Three of its chords fold, at the three azimuths above.
- A flat shoulder ring between the same radii refuses on the planar lane at the same δ, as `Triangulation`. So the defect is the boundary's, on two lanes.
- It is narrow: 3 δ of 42 on that ring, and only while the large rim has 9 chords or fewer.
- On the thin torus the folds walk onto the rim for 18 and 31 rounds. At N = 5 exactly two nodes stand past a chord.

**Still being measured.**
- The frustum with its large rim split by hand at the three azimuths (expected: meshes, closed).
- The thin-torus cell with its folded nodes left out (expected: meshes).
- One read on a thick torus: a bottom-rim point against a top-rim chord. Both designers computed that it reads "past" at any tube thickness, which is why item 2 lists three surfaces. If it reads otherwise, the list is struck and item 2 covers every face. You need not decide that unless the read surprises.

**Not chosen.**
- Dropping lens points before triangulating. It needs a rule for which chords a point stands beside, which the triangulation answers for free. It would also move meshes that are fine today.
- An even finer count on the rim. Up to 71 chords for a face 0.1% of its radius wide, where a cut adds one to three points.
- One shared count for both rims. It chords a taper's small end as its large one and would change PR 8752's input.
- The chord rule stated on the walk's own triangles. The same boundary fails on the planar lane and would fail on a cone face with a hole.
- Refusal only. True, but an everyday chamfer would still refuse at some δ.
- Loosening the fold test. `[mesh.winding]` promises against exactly this triangle.

**The text.**
- "Rim chords use the face's grid step" (your review, S29) gains: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords (the triangle of the chord and the point is wound against the face, by the one fold read) with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Such a face unrolls flat, so a point past a chord there is a boundary that crosses itself, and no triangulation of it is wound outward. Every face is read against the same chords and the cuts are applied together, so no order of edges is read."
- "The lattice keeps clear of the boundary" (your PR 6966) gains: "A point the lane placed that the triangulation joins to a boundary chord it stands past is taken out for good, and the face is triangulated again; no point is added for such a fold. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a point there is not one of the face's. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."

**Confidence.**
- Two causes, two homes: `likely`.
- No lane can mesh the crossing boundary: `sure` on a plane (measured), `likely` on a cone.
- Today's torus cure cannot converge: `sure`.
- Item 1 mends the traced torus faces, N = 5 included: `likely`, being measured.
- The cuts always end: `sure` between two rims of one axis, unproved where two arcs both bow into a face. A budget and item 3's refusal cover that.

**After round 5 (shown B's round 4 reply):**

**Changed lines in my `## For Ev`.**

- Under "Still being measured", the third bullet becomes: "One read on a thick torus: a bottom-rim point against a top-rim chord. Both designers computed that it reads 'past' at any tube thickness. Either answer leaves item 2 as written: its three surfaces are named because they unroll flat, which does not depend on that read."
- Under "The text", the second addition becomes: "A point the lane placed that the triangulation joins to a boundary chord it stands past is taken out for good, and the face is triangulated again; no point is added for such a fold. The surface between a chord and its arc, the chord's lens, is inside the chart's polygon and outside the mesh's, so a triangle from the chord to a point there is wound against the face. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant: its chords are the cause, and δ is the lever."
- Nothing else in it changes.

</details>

<details><summary>Designer B, for Ev, as written (first report, then each round's reply)</summary>

**Recommendation: one missing idea fixes both lanes. Call it the *lens* of a boundary chord: the thin sliver of a face that lies between the arc and the straight chord the mesh draws in its place.** The face's chart counts that sliver as inside the face, but the mesh's boundary puts it outside. Any mesh point in it, joined to that chord, makes a folded triangle. Nothing in the mesher represents this sliver today. The fix is to say once, beside the fold read, what "past a boundary chord" means, and to apply that test up front in two places:

1. **The chord pass** (an extension of the rim-chord rule): an edge is chorded until no boundary point of either face it bounds lies in the lens of one of its chords. This cures the walk's frustum (`a-shallow-frustum-walks-into-a-fold`).
2. **The lattice** (an extension of "the lattice keeps clear of the boundary"): a node is not laid where it lies in a lens. Nothing is merged or moved, as now. This cures the torus less a box (`a-thin-torus-less-a-box-folds-past-its-rim-chord`).

The walk is unchanged. The fold cure stays for the folds it can cure (beside a sphere's pole). A fold over a boundary chord refuses at once rather than spending 32 rounds, because no number of rounds cures it (premise 2). Confidence in the recommendation: **likely**.

**Premise check: the question as asked would get a patch.**
- **The frustum is not a defect of the walk, and the chart arm would refuse it too.** Computed for the traced body (rims 0.95 and 1, the large rim in 9 chords of 40°, the small rim in 8 of 45°). Seen down the axis, the small rim's corner at 225° (radius 0.95) pokes past the large rim's chord, which passes 0.943 from the axis there. Around a point in that overlap, the boundary alone has a winding of −1. So every triangulation of those boundary points, with or without added points on the face, holds a triangle wound backwards in that view. The cone is a near-flat graph with a slope of about 11°. A triangle through three of its points tilts no more than that, so a triangle wound backwards in that view is folded. I computed that; the tilt bound is a standard property I assume, not prove. No walk order and no other lane can mesh this boundary outward. The rims' chord counts are what is wrong for this face.
- **The torus cure cannot converge, by construction.** Computed: when a triangle has one side on a chord and its third corner past it, its centroid is also past the chord, a third as deep and nearer the rim. So each round's point folds again, one step closer to the rim. That is exactly what the trace measured (points within 1e-8 of the rim).
- **The two refusals are one case: a rim chord's sag reaches across most of the face.** Computed from the traced numbers:
  - The frustum's 40° chord sags 0.060, which is more than the 0.05 gap between its rims.
  - The torus at N = 8 (tube 0.1, box at x ≥ 0.85): the 49.4° chord sags 0.091, against a tube of 0.1.
  - The torus at N = 5 (tube 0.25): the 80° chord sags 0.234, against a tube of 0.25.
  - At N = 8 with a tube of 0.25 the sag is at most 0.094, and that body meshes.
- **Neither existing rule reads the sag.** The rim-chord rule limits how far a chord runs along the edge, one lattice step on each chart axis. It says nothing about how deep the chord cuts into the face. The clearance keeps nodes a box of their own step away from the chart's side, and in the chart a rim is a straight line. On the thin torus the lens is about 0.9 rad deep in the tube angle, roughly one whole lattice step. So even the planned half-step clearance would not keep nodes out of it (computed).

**Worked example (computed).** The frustum at δ 0.0728 with the large rim in 10 chords of 36° instead of 9: a chord now sags 0.049, under the 0.05 gap. The worst small-rim corner (225°, 9° from the chord's middle) sits at 0.938, inside the chord's 0.951. Every triangle the walk writes then faces outward. The large rim is shared with the outer cylinder wall, and that wall gets the same ten chords.

**What this makes true, and what it costs.**
- No vertex of a face's mesh lies past a chord of that face's own boundary. So the walk's refusal over a rim becomes a backstop that should never fire. On a walked cylinder the only remaining way to fold is a piece wider than a quarter turn, which N ≥ 5 already excludes.
- Meshes change only where a point actually sits in a lens. In practice that means faces thinner than about one chord sag: small chamfers and steps on turned parts, thin tubes, torus fillets, all at a coarse δ. Those faces get finer rims, which is the coarsest chording that keeps `[mesh.winding]`. A fillet ring of width 0.1 on radius 1 needs about 7 chords (computed).
- An edge's chords now depend on the other edges of its two faces. The chord pass becomes a refinement repeated until nothing changes: it only ever refines, it does not depend on order, and the mesh stays a function of (body, δ).
- **Unsure:** whether that repetition always ends. Where two edges of one face meet tangentially (a corner of zero angle), the gap shrinks along with the chords. It then needs a budget and a typed refusal that names the cause. This should be measured before building.
- **Unsure:** whether a point the lane adds later (a correction's side midpoint) can land in a lens. If it can, the lane must place it by the same test or refuse typed. Measure first.
- It is reversible: both are additions to existing clauses.
- It should unblock PR 8752's N = 5 (likely). The N = 5 torus refusal is this case, and the walk's case is cured at every N.

**Other answers I weighed and rejected:**
- **Make the walk pick third corners off the chord's middle, or send shallow frustums to the chart arm.** Neither can work on the traced body (premise 1).
- **Chord every rim so that its lens is below the clearance band, everywhere.** This needs no new test, but the lens passes 1/16 of a step once δ/r is above about 0.03. That would densify ordinary rims at ordinary δ, against "as coarse as possible".
- **Refuse typed, naming δ as the lever.** The reason would be true, but it refuses valid bodies the viewer asks for at a coarse δ, and finer chords mesh them.
- **Narrow `[mesh.winding]` for faces thinner than a sag.** That breaks a promise you ratified per triangle.
- **Runner-up: the same test, applied after the fact.** A fold over a chord splits that chord, and both faces are meshed again. It covers points placed later too, at the cost of a retry loop across faces. It ends in the same meshes with worse structure. I lean to deciding before the first attempt, which matches how the clearance was ratified.

**Ratified text this changes (yours to approve):**
- `[mesh.sizing]` "Rim chords use the face's grid step" (your review, S29): it gains the lens clause.
- "The lattice keeps clear of the boundary" (your PR 6966): it gains the lens beside the clearance box. The box and its planned move to 1/2 are untouched, because they serve a different purpose (no triangle of zero area).
- The `FoldedTriangle` doc and the trimmed lane's fold comment are re-worded so that they no longer offer the cure as the remedy for a fold over a chord.

**After round 1 (shown A's first report):**

**Recommendation.** A triangle folded over a rim's chord comes from one of two causes, and each is mended where it starts. Confidence: likely.

1. **The point past the chord is one the mesher placed** (the thin torus). That point is taken out and the face is triangulated again. No point is ever added for such a fold. This adds a second half to the rule you approved on PR 6966, "the lattice keeps clear of the boundary".
2. **The point past the chord is another boundary point of the same face** (the shallow frustum). The chord pass, which picks every edge's points before any face is meshed, cuts that chord at the point's azimuth. The point then sits at a chord's end, where it cannot fold. This adds a clause to the rim-chord rule.
3. **What neither reaches refuses under its own name**, "this face's chords cross at this δ", with δ as the lever, not as `FoldedTriangle`.

**Terms.**
- *Chord*: the straight segment the mesh draws between neighbouring boundary points.
- *Past a chord*: the triangle made of the chord and the point faces into the surface, by the mesher's one fold test. On a flat ring this means the point lies between the chord and its arc.
- *The walk*: the lane that meshes a cylinder or cone face from its two rims only.
- *The chart arm*: the lane that lays its own grid of points and triangulates them with the boundary.

**Premise check.**
- **No lane could mesh the frustum's boundary.** Its rims (9 and 8 chords) cross: the small rim's point at 225° lies past the large rim's chord from 200° to 240° (computed). A boundary that crosses itself has no triangulation wound one way. The chart arm would refuse it too, as a crossing boundary (read, not run). The cause is the chord counts: each rim is chorded from its own circle, and nothing relates two rims of one face.
- **The torus's current cure can never succeed.** It adds a point at the folded triangle's centre, and that centre is past the same chord, a third as deep (computed, sure). The traces show these points walking onto the rim for 18 and 31 rounds.

**What changes.**
- Taking a point out happens only after a fold, so a face that meshes today is untouched (sure). The rounds are bounded by the number of points the mesher placed.
- A point taken out is never offered again. A point the error correction wanted there then leaves its face refused as over δ, which is a true, existing refusal.
- The cut happens only where a boundary point is past a chord, so meshes elsewhere are unchanged. Example: at δ 0.0728 the frustum's large rim gains three points (12 in all, uneven), and its small rim is unchanged.
- The cut applies to every face whose boundary crosses itself this way, including a flat shoulder ring. It is applied in rounds, so the result does not depend on the order edges are visited in. On two rims of one axis it ends after one or two rounds (computed). Where two edges meet tangentially it may not end, and the face refuses under item 3.
- I rejected giving a walked face's two rims one count. It densifies a taper's small end, does nothing for split edges or a flat ring, and would remove the quarter-turn width PR 8752 rests on.
- PR 8752's question is unchanged: the walked cylinder's quarter turn still binds. Its "5 is expected" still waits on item 1 being measured to mend the N = 5 torus.
- Reversible: yes. Each change is one clause added, and neither retires anything.

**Text this changes (yours to approve).** Two sentences, one under each of the two `[mesh.sizing]` bullets:
- Rim chords: "A face's boundary points stand inside every chord of its boundary: where one stands past a chord of its face, the chord pass cuts that chord at the point's foot, until none does."
- The lattice keeps clear: "A point the lane places that the triangulation joins to a boundary chord it stands past is taken out, never offered again, and the face is triangulated again; no point is added for such a fold."

**Confidence.**
- Two causes, two homes: likely.
- The frustum has no triangulation: sure for a flat ring, likely on the cone.
- The torus's current cure cannot converge: sure.
- Item 1 meshes the traced torus bodies: likely, unmeasured.
- The cut over one shared count: likely.

**After round 2 (shown A's round 1 reply):**

**Decision asked.** Approve a sentence added to each of two `[mesh.sizing]` bullets. Both designers agree on the answer. Confidence: likely.

**The defect.**
- The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of the face between a chord and its arc is that chord's *lens*. The face's chart counts the lens as inside the face; the mesh's boundary leaves it outside.
- A point in a lens, joined to its chord, makes a triangle that faces into the surface, which `[mesh.winding]` refuses.
- This happens when a chord's sag reaches across most of the face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ. Nothing in the mesher represents the lens today.

**The two refusals have different causes.**
- **The shallow frustum: the boundary is wrong.** Its two rims are chorded separately (9 and 8 chords), and a small-rim point lands in a large-rim chord's lens. No lane can triangulate that boundary outward (computed). The fix belongs in the chord pass, the step that picks every edge's points before any face is meshed.
- **The thin torus: the mesher's own point is wrong.** A grid point the mesher laid sits in a rim chord's lens. Today's cure adds the folded triangle's centre, which lies in the same lens nearer the rim. It cannot converge (computed; the traces show 18 and 31 rounds). The point has to go, not gain a neighbour.

**The rules.**
1. **The mesher's own point.** A point the mesher placed that its triangulation joins to a chord the point stands past is taken out, and the face is triangulated again. No point is added for such a fold. A face that meshes today is untouched (sure).
2. **The boundary of a walked face.** The *walk* meshes a cylinder or cone face from its two rims alone. Where the walk's triangle on a rim chord would face inward, that chord gains a point at the other rim's offending azimuth, and this repeats until none does.
   - It always ends, because it only copies azimuths the face already has.
   - It changes nothing where no fold would happen.
   - Example: on the measured frustum at δ 0.0728, the large rim goes from 9 chords to 12 (15° to 40° wide); the small rim keeps its 8.
   - If a flat shoulder ring (planar) is measured to fail the same way, the rule covers planar faces too.
3. **What neither rule reaches refuses under its own name.** That is a triangle of boundary points alone facing inward: a tube thinner than its rim's sag at this δ, or a walked cylinder piece past a quarter turn. The refusal says the chords are the cause and δ is the lever. The centre cure is kept only for folds beside a sphere's pole.

**Rejected:**
- Dropping lens points before triangulating. The only workable test also flags points across a thick tube, and it would move meshes that are fine today.
- Applying the boundary rule to every face. On a torus, a bottom-rim point under a top-rim chord reads "past" at any tube thickness (computed).
- A finer even count. 71 chords for a face 0.1% of its radius wide, where a cut adds one to three points.
- One shared count for both rims. It densifies a taper's small end and would change PR 8752's input.

**Consequences.**
- PR 8752's clause is unchanged: the walked cylinder's quarter turn still binds. The N = 5 torus refusal is expected to go (one measurement outstanding).
- The clearance box and its planned move to 1/2 are untouched. 1/2 would not reach a lens, which is as deep as the rim's sag.
- Both changes are additions to clauses, so they can be reversed.

**The text.** "Rim chords use the face's grid step" (your review, S29) and "The lattice keeps clear of the boundary" (your PR 6966) each gain the sentences above, in the README's own style.

**After round 3 (shown A's round 2 reply and the measurements):**

**Decision asked.** Approve one sentence or two under each of two `[mesh.sizing]` bullets you approved earlier. Both designers recommend the same answer. Confidence: likely.

**The defect.**
- The mesh draws a boundary circle (a *rim*) as straight *chords*.
- A point is *past a chord* when the triangle made of the chord and the point faces into the surface, by the mesher's one fold test. On a flat ring that means the point lies between the chord and its arc.
- That sliver is inside the face as the chart draws it and outside the face as the mesh bounds it, and nothing in the mesher knows it.
- It shows up when a chord's sag reaches across most of a face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ.

**What to do.**
1. **A point the mesher placed that stands past a chord** (the thin torus) is taken out, not placed again, and the face is triangulated again. No point is added for such a fold.
   - Today's cure adds the folded triangle's centre. That centre is past the same chord and nearer the rim, so it cannot succeed at any budget (computed, sure; the traces show 18 and 31 rounds).
   - A face that meshes today with no fold is untouched (sure).
2. **A boundary point that stands past a chord of the same face, on a plane, cylinder or cone face:** the chord pass cuts that chord at the point's azimuth before any face is meshed.
   - These surfaces unroll flat. There, such a point means the face's boundary crosses itself, and no lane can mesh it.
   - It was measured on two lanes: the frustum refuses on the walk, and a flat ring with the same radii refuses on the planar lane.
   - Example: on the measured frustum at δ 0.0728 the large rim gains points at 135°, 180° and 225° (9 chords become 12, uneven), and the small rim keeps its 8.
   - Rims change only where a point is past a chord.
3. **A triangle of boundary points alone that still faces inward** (for example a tube thinner than its rim's sag) refuses at once under its own name: the chords are the cause, and δ is the lever. It is no longer called `FoldedTriangle`.
4. **The centre cure stays only for folds with no boundary chord** (beside a sphere's pole).

**What else it means.**
- PR 8752's question is unchanged: the walked cylinder's quarter turn still binds.
- The N = 5 torus refusal is expected to go. At N = 5 only one node per rim row stands past its chord (measured), and rule 1 takes it out.
- The clearance box and its planned move to 1/2 are untouched; 1/2 would not reach the sliver.
- Both changes are added sentences, so they are reversible.

**Not chosen:**
- Dropping such points before triangulating. The only workable test also flags points across a thick tube, and it would move meshes that are fine today.
- One shared chord count for both rims. It densifies small ends and would change PR 8752.
- Even finer counts. Up to 71 chords where a cut adds one to three points.
- The chord rule on every surface. On a torus a far rim's point reads "past" at any tube thickness (computed; one measurement pending). If that read surprises, the rule simply drops its surface list.

**The text.**
- "Rim chords use the face's grid step" (your review, S29) gains: "A plane, cylinder or cone face's boundary does not cross itself in the face. Where a boundary point of such a face stands past one of that face's chords, by the one fold read with its foot strictly inside the chord, the chord takes a point at that foot, until none does. Every face is read against the same chords, and the cuts are applied together, so no order of edges is read."
- "The lattice keeps clear of the boundary" (your PR 6966) gains: "A point the lane places stands inside the face its chords bound. Where the triangulation joins such a point to a boundary chord it stands past, the point is taken out, not placed again, and the face is triangulated again. No point is added for such a fold. A triangle of boundary points alone that is wound against its face refuses typed, under its own variant."

**After round 4 (shown A's round 3 reply):**

**Decision asked.** Approve two additions to `[mesh.sizing]`, one under each of two bullets you approved earlier: "Rim chords use the face's grid step" (your review, S29) and "The lattice keeps clear of the boundary" (your PR 6966). Both designers recommend the same text. Confidence: likely.

**The defect.**
- The mesh draws a boundary circle (a *rim*) as straight *chords*. The sliver of a face between a chord and its arc is that chord's *lens*. The face's chart counts it as inside the face; the mesh's boundary leaves it outside.
- A point in a lens, joined to its chord, makes a triangle that faces into the surface. That is the fold `[mesh.winding]` refuses.
- It happens when a chord's sag reaches across the face: a small chamfer or step on a turned part, or a thin tube, at a coarse δ. Nothing in the mesher knows the lens today.

**The rules.**
1. **A point the mesher placed that stands past a chord** (the thin torus) is taken out for good, and the face is triangulated again. No point is added.
   - Today's cure adds the folded triangle's centre, which is past the same chord and nearer the rim, so it can never succeed (computed, sure; measured as 18 and 31 rounds walking onto the rim).
   - A face that meshes today is untouched (sure).
2. **A boundary point that stands past a chord of the same face, on a plane, cylinder or cone face:** the chord pass cuts that chord at the point's foot before any face is meshed.
   - These surfaces unroll flat, so such a point means the face's boundary crosses itself, and no lane could mesh it outward.
   - The rule holds whichever lane meshes the face, including a chamfer with a slot or hole through it, which today would refuse.
3. **A triangle of boundary points alone that still faces inward** (for example a tube thinner than its rim's sag) refuses at once under its own name: the chords are the cause, and δ is the lever.
4. **The centre cure stays only for folds with no boundary chord** (beside a sphere's pole).

**What it does to meshes.**
- Rims change only where a point is past a chord. On the measured frustum at δ 0.0728 the large rim goes from 9 chords to 12 (15° to 40° wide), and the small rim keeps its 8. Elsewhere nothing moves.
- PR 8752's question is unchanged: the walked cylinder's quarter turn still binds.
- The clearance box and its planned move to 1/2 are untouched. 1/2 would not reach a lens, which is as deep as the rim's sag.
- Both additions can be reversed.

**Measured.**
- The shallow frustum folds at three chords (135°, 180°, 225°), exactly as computed.
- A flat shoulder ring with the same radii refuses on the planar lane at the same δ, under a crossing-boundary error. So this is not the cone's defect alone.
- The defect is narrow: 3 δ of 42 on that ring, and only when the large rim has 9 chords or fewer.
- On the N = 5 torus only the nodes under chord middles are past their chords. Rule 1 takes out two.

**Still being measured** (all expected to agree):
- the frustum with its large rim split by hand at the three points (expected: meshes, closed);
- the traced thin-torus cell, and the N = 5 face, with their folded nodes left out (expected: both mesh);
- one fold read across a torus half-tube. Either answer leaves the rules as written.

**Not chosen, and why:**
- **Drop such points before triangulating.** The only workable test also flags points across a thick tube, and it moves meshes that are fine today.
- **Cut every surface.** On a torus a far rim's point reads "past" at any tube thickness, which is not a crossing. That would cut thick tubes that mesh today.
- **One shared chord count for both rims.** It densifies a taper's small end and would change PR 8752.
- **Finer even counts.** Up to 71 chords where a cut adds one to three points.
- **Keep the centre cure, or refuse naming δ only.** The cure cannot succeed, and a refusal alone turns away everyday chamfers that a cut meshes.

**Confidence.**
- Two causes, two homes: likely.
- No lane can mesh the frustum's boundary: sure for the flat ring (measured), likely on the cone.
- Rule 1 mends the traced torus cells and the N = 5 face: likely, measurement running.

**After round 5 (shown A's round 4 reply):**

**Changed lines in my `## For Ev`.** Only the half-tube line under "Still being measured" changes. It replaces the claim, in my round 4 version, that either answer leaves the rules as written; if the read surprises, the designers now differ:

- One read on a thick torus is still out: a bottom-rim point against a top-rim chord. Both designers computed that it reads "past" at any tube thickness, so neither cuts torus or sphere faces. If it reads otherwise, the designers differ, and you need not decide unless it does:
  - **Keep the three surfaces.** The rule's reason, a boundary that crosses itself in a face that unrolls flat, is proven only there.
  - **Strike the list.** One rule with no special case, with the cuts counted over the test suites as the guard.
  - I lean to keeping the list.

**After round 6 (shown A's round 5 reply, asked whether it signs the one changed clause):**

I sign the change. As written, "not one of the face's" excludes every point in a lens, which is the before-triangulating rule we rejected. The new clause only states why a triangle from the chord to such a point folds, which is exactly what rule 1 acts on. With it, the two designers agree on every point, and Ev has no conditional to decide.

For my `## For Ev`, only the half-tube line under "Still being measured" changes again. It now reads: "Either answer leaves item 2 as written: its three surfaces are named because they unroll flat."

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
