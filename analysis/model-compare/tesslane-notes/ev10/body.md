**Two things to decide, both in the diff: the `MAX_ANGULAR_TURNS` clause of `crates/mesh/README.md`. Two designers weighed it over three rounds and agree on both. N does not move in this PR.**

On PR 8683 you asked what the reason for 8 was, and said to look at decreasing it. 8 has no derived reason. The designers' answer is that N should not be picked at all, by an agent or by eye: it is computed from what the lanes need, and what they need is expected to give **5**.

**1. Is how round a thing looks, where δ asks nothing of it, any concern of the certified mesher?** Recommended: no.

N is read only where δ's own step is wider than the cap: at 8, on a round of radius under about 10·δ. The mesh there is within δ at any N; N decides whether such a cylinder is an octagonal prism or a pentagonal one. `[tolerance.chordal]` says the certified tessellator's criterion is distance only, with no angular one, and `[mesh.sizing]` asks for the coarsest mesh the promises allow, so the text already answers no. I am asking because I found no words of yours behind that paragraph of `[tolerance.chordal]` (the earliest commit I can see carrying it is a doc sweep of 2026-08-03), and this is the first place it costs something you can see.

What you would see is little: at 6, 82 of the tour's 83 STLs keep their triangle count and one loses four triangles, because the tour's δ is fine enough that the cap seldom binds. A small hole or fillet under a coarse export δ is where it shows.

*The alternative:* yes, a round thing owes a minimum look. Then N stays a chosen number (8, or one you pick from frames), the clause says it is a look, and `[tolerance.chordal]` gains its first angular criterion. Both designers lean against: it is a display promise inside the certified mesher, and if you want it, it is the viewer's to make.

**2. Does a width hold N up only where a wider piece gives a wrong mesh, or a refusal the lane cannot cure?** Recommended: yes.

Each lane that needs a piece of a turn narrower than some width states it, as a named constant beside the lane with its reason, and N is the least count, three or more, whose piece is under all of them. The question is what counts as needing.

- Most faces are triangulated by an arm that, when a triangle comes out folded (wound into the face), adds a point and tries again. Under the recommendation that is a first guess being corrected, which is how `[mesh.sizing]` already treats a step ("The step is a first guess, and the certificate decides"). It states no width.
- A walked face (two rims joined by one row of triangles) refuses at the first fold and has no cure, so it does state one: on a cylinder a walked triangle folds once it spans a quarter turn. The cap is 86.4° at 5 pieces and 112.5° at 4. Hence 5.

*The alternative:* a width counts wherever a wider piece can fold a triangle, cured or not. Then the curing arm's boundary triangles count too (they reach a little over one piece), and N is 6 today, and 7 if the boundary clearance goes to half a step as planned. For it: no face leans on the fold cure by design. Against it: N then follows another lane's constant, and the mesh is finer than any promise asks. Each designer began on one side of this, they crossed in round 1, and met on the recommendation in round 2.

**What this PR does not do.** It does not change N, and nothing in it merges until you answer.
- The clause's sentence "One binds: a walked cylinder face…" is by reading. The trace that confirms it (a walked cylinder forced to a piece past a quarter turn folds at 4 and not at 5) and four others are listed in `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`. If they name another lane, the sentence and the number follow them; I will say here what they find.
- After your answer, the unit that states the widths, computes N and makes the count pins follow it stacks on this branch, and the two merge together, as the cap's did.

**Measured so far** (hosted, every row of `mesh` and `sweep`, with only N changed): at 6, one refusal beyond main's, a sphere face with a circle 1e-7 from its pole, which looks like a filed defect's class (untraced); at 5 in `mesh`, one refusal, under a test-only switch that forces every split (`sweep` at 5 is running); at 4 and 3, faces refuse naturally and one lays no lattice. Two rows that bound a thin body's meshed volume move at every N below 8; they pin a measurement, not a promise, and belong to the thin-body row (`work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`). The tables are in the row named above.

**Not yours:** the traces, the count pins, the stale doc lines, and the value of N once the rule stands.

The measurement, the row and the log entry are merged (PR 8754), so the other tracks see them now; this PR's diff is the clause and the design-fork log's row.

<details><summary>Designer A, for Ev, as written (first report, then each round's reply)</summary>

**Recommendation (likely).** Give the cap the reason it actually has, and compute N from it instead of choosing it.

- **The reason is `[mesh.winding]`, not a count of chords.** Distance never limits how wide a piece may be; the outward-winding promise does. On a cylinder or cone, take a triangle with a short side along a circle of the surface and its third corner ψ round the axis from that side. Its normal's dot with the outward normal at the third corner is h·cos ψ on a cylinder (h the height between them), and t·cos ψ − a·(cos²α·cos ψ + sin²α) on a cone (slants a and t, half-angle α). So at a quarter turn the triangle reads as wound into the face and the face refuses `FoldedTriangle` (sure: computed, and `trimmed.rs`'s module docs already say it of cones, as measured).
- **The value follows.** The README's own bound on a triangle beside a boundary is a reach of `1 + BOUNDARY_CLEARANCE` lattice steps. N is the least count whose cap, times that reach, is under a quarter turn. Today that is **6** (70° × 17/16 = 74.4°; at 5 it is 91.8°). It becomes **7** when the clearance goes to the half step the README says it is headed for (58.8° × 1.5 = 88.2°; 6 would give 105°).
- **Do not move the number yet.** The three fold refusals at N = 6 and 5 are untraced. They decide whether this reason is the whole floor.

**Premise check.**
- "N is what a round thing looks like when δ is larger than the body" understates it. The cap is the step on every round of radius under about 10.4·δ at any δ (5.5·δ at N = 6): every small hole and fillet of an ordinary export, and at the viewer's opening 0.1 mm every round under about 1 mm. A body under a huge δ is the rare reader.
- One number carries two things. The lanes read a *width* (half and quarter turns); the README justifies a *count* ("a polygon of at least eight chords"). Structure needs only three pieces a turn: a closed rim that is a polygon, and lattice lines between a vertex's two copies a period apart. Nothing structural needs eight.
- The row's list of what needs a piece's width is partly stale: `walk.rs` and `curved.rs` no longer exist. The live quarter-turn reads are `trimmed::reach_graded` (a cone face's span) and `join::point_at` (a torus side's foot, a test not a premise). `join.rs`'s doc also says no lane lays a side wider than a quarter turn, which is true only while N ≥ 5.

**What the measurement is evidence of.** Mostly tests pinning what no clause promises; beneath that, a ratified promise whose cost in width nobody derived. It does not show a number that is too high or premises at 8.
- N = 6, the pole-circle refusal: one cell of a 72-cell map of an open filed defect (the sphere arm triangulates in one affine image of its chart). That row's file says the refusing cells moved on earlier sizing changes. The test stops at its first red cell, so the other 71 at N = 6 are unread. That it is this defect and not a width: likely, untraced. On a sphere the lemma above gives no width limit (a fold there is one sign for the whole triangle).
- N = 6, the two volume rows: both assert relations their own docs call measured, and the README says δ does not bound volume (your answer on PR 7592). The bored ball's upper bound of 1 is also not a true relation: a hexagonal bore removes less than the round one, so the mesh can enclose more than the body (sure).
- N = 5, the bored ball at δ 1e9: under a test-only switch that splits every inside side of every face. A filed row already records that such forced splits fold some pieces. The 91.8° above agrees with a fold first appearing at 5, but nothing traces it.
- N = 4 and 3: natural `FoldedTriangle` refusals (the cap is 112.5° and 160°, past the quarter turn), plus two tests whose own reading needs a lattice or a split that the coarser mesh rightly does not make.

**The promise at a δ larger than the body.** Exactly the general one, with nothing added: within δ (vacuous there), a closed manifold, every triangle outward at its corners and resolved. No volume and no look are promised, and nothing promises that every body meshes: a typed refusal is always allowed, so lowering N can only cost bodies that newly refuse.
- STL export: gets that, plus the per-shell sign check the thin-body row owes. A round smaller than about 10·δ exports as an N-gon, which is what the chosen δ asked for.
- The picture and the pick (the pick reads the picture's mesh): N is read only on rounds under about 10·δ. At N = 6 the tour moved one STL of 83, by four triangles.
- The viewer's scale probe (every body at δ 1e9): reads a triangle count and the extent of the points, and falls back if the mesh refuses. At 6 pieces a circle's points span at least 87% of its diameter (92% at 8).

**Is a constant count per turn the right thing?** A constant *width* is: the lemma is an angle about the axis, the same at every radius and every δ. The count per turn is its consequence. As a look it is the wrong tool in the wrong place: `[tolerance.chordal]` says the certified tessellator has no angular criterion and a display mesh gets its own.

**The answers, as final states.**
1. **N derived from the winding (recommended).** `sizing` names the quarter turn once; the cap stays in its family (N + 1)/N², off the round fractions; N is asserted or computed as the least count with cap × (1 + clearance) under it. `join.rs`'s doc and `reach_graded`'s exemption cite the same name. The fold census remains what decides, as the certificate does for δ.
   - Makes true: the number has a reason, and it moves by itself when the clearance moves.
   - Leaves possible: a lane whose triangles reach further than the README's bound still folds and refuses; the rowless cylinder arm has no reach bound at all.
   - Consequence: a cylinder under a huge δ is a hexagonal prism. A wall triangle beside a hole reaches 74° round; at five pieces it would reach 92° and read as folded.
   - Reversible: one constant.
2. **Three pieces a turn**, the structural least. Coarsest, but every lane would have to keep its triangles' reach under a quarter turn while pieces are up to 160° wide. That is work done to get a less precise mesh, which `[mesh.sizing]` rules out in your words (PR 7486). Not recommended (sure).
3. **Keep 8 because round things should look round.** A display criterion inside the certified tessellator, against `[tolerance.chordal]`. If you want that promise it is a new one, and the viewer's.
4. **Keep 8 as it is.** It still has no reason. By accident it has room for the clearance's move (50.6° × 1.5 = 75.9°); a 6 picked by measurement alone would not have.

**Ratified text I would change** (`crates/mesh/README.md`).
- The `MAX_ANGULAR_TURNS` line under "The mesher's other constants" was written by the cap's PR on 2026-12-07 and merged with your "looking to decrease N". Its kind stops being "structural: at least eight chords" and becomes the winding's width. "At least N chords, lattice lines between a period's copies" stays as a consequence that needs only three.
- `[mesh.winding]` gains one bullet: the winding bounds how far round an axis a triangle may reach (the lemma); the cap is the first guess and the fold census decides.
- `[tolerance.chordal]` is unchanged. It is why answer 3 has no home.

**Yours to decide.** (a) Whether this reason goes into the page. (b) Whether a coarse mesh owes anyone a look; the text today says no.

**Not a question.** The number, once the reason stands and the traces are in. Re-pinning the roughly 15 count rows. The volume rows (answered on PR 7592). The pole-circle cell (a filed defect).

**Confidence.** The reason: likely. The quarter-turn lemma for a side along a circle: sure. That the README's reach bound is the binding one in every lane: unsure; it is what the traces test. 6 today: likely, conditional on them.

**After round 1 (shown B's first report):**

**Position after reading: moved.** I now hold the other report's final state: each lane states the width it needs, and N is the least count, three or more, under all of them. My winding lemma survives as the reason behind a quarter-turn entry, not as a separate derivation. I withdraw "6 today, 7 when the clearance moves" as the expected value; I now expect 5 (likely).

**1. What moved me, and what did not.**
- Moved: "the least value the lanes *as written* allow". My derivation required that no boundary triangle could fold by construction. `[mesh.sizing]` says the opposite of its own steps: the step is a first guess from one cell, a check decides, and "where there is none [no proof], nothing is owed and nothing is shrunk in its place". The winding is checked the same way: the fold census reads every triangle, and the chart lane cures a fold by adding a point (up to 32 rounds). Shrinking the cap from 86° to 70° so that a worst-case boundary triangle provably cannot fold is the margin that clause forbids. So my first argument is answered on the value, and stands on the lemma.
- Moved: `reach_graded`'s quarter turn is about the face's window, not a piece. It is also the cone lane's own cure for the same lemma, by grading rows, independent of N.
- Corrected: my figure for the scale probe. A circle's points span at least 2r·cos(cap/2), which is 82% of the diameter at N = 6 and 90% at 8 (I gave 87% and 92%, for equal pieces).
- Not moved: the lemma is true (sure). On a cylinder or cone, a triangle whose third corner is a quarter turn round from a short side along a circle reads as wound into the face.
- Not moved, and missing from the other report: the bored ball's refusal at N = 5 runs under a test-only switch that splits every inside side. A filed row already records that such forced splits fold pieces. It is not a natural refusal. The natural ones begin at N = 4.

**2. One final state or two?** One. The other report is the general form; mine named one entry and claimed it binds. What differs is the rule for admitting an entry. I accept theirs: a width counts when breaking it gives a wrong mesh or a refusal the lane cannot cure, and a refusal that N = 8 also reaches at some other δ or geometry is a defect, not a width.
- Under that rule the winding width has two forms. Over one piece (a lattice cell or a walked chord) it is a half turn, which is the floor of three again.
- Over a boundary triangle's reach it is a quarter turn, and no lane as written *assumes* it: every lane tests it. It binds only where a fold is refused with no cure. The join's split is such a place (a piece that folds refuses its face); whether a wide piece is what folds there is not traced.

**3. Where 6 against 3, 4 or 5 comes from.** I multiplied the cap by the README's boundary reach (1 + clearance) and demanded no fold; they counted only widths a lane assumes. The premise a trace must settle: on the bored ball at N = 4 (δ 3, no forcing), which lane raises `FoldedTriangle`, how far round the folded triangle reaches, and whether that lane has a cure. My expectation: the piece first passes a quarter turn at N = 4 (112.5°; 86.4° at 5), the join refuses on it, and N = 5 is the least count under that width. Only a natural fold at N = 5 with reach between 86° and 92° would restore 6.

**4. The two sentences.**
- "Nobody rewrites a lane only to bring N down": held, as in my first report.
- "N moves by itself when the clearance moves": held only conditionally. N is computed, so it moves when any stated width moves. The clearance is one of those only if a lane states a width over the boundary reach, which I no longer expect. When the clearance goes to half a step, what should be measured is fold rounds beside the boundary, in that unit.

**5. Yours to decide, a line each.**
- (a) Is how round a thing looks, at a δ that asks nothing of it, any concern of the certified mesher? Both reports say no. A yes means amending `[tolerance.chordal]` and keeping 8 as a look.
- (b) Does a width hold N up only when breaking it gives a wrong mesh or a refusal the lane cannot cure? I recommend yes; it follows `[mesh.sizing]`'s rule for steps.

The `MAX_ANGULAR_TURNS` line I would sign (the only clause I would touch; I withdraw my proposed `[mesh.winding]` bullet, since no lane assumes it):

> **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an angular window, in turns: (N + 1)/N², with N = `PIECES_PER_TURN`. N is computed, not chosen: the least count, three or more, whose piece is narrower than every width a lane states it needs. Each such width is a named constant beside its lane, with its reason. Three is the floor: a closed rim has to be a polygon, and a vertex seen at both ends of a period has lattice lines between its copies. N is not a measure of how round a thing looks; the certified mesher has no angular criterion (`[tolerance.chordal]`). No lane is rewritten to bring N down. Among the widths that keep a whole turn at N pieces, this one puts every whole Nth of a turn furthest from a count's edge, 1/(N + 1) of a piece. It is applied once, in `sizing::turn_step` … (the rest as it stands).

**6. Before the number moves, in order.**
1. Re-read `crates/mesh/src` for every live read of a piece's width; the row's table names deleted files.
2. Trace the natural `FoldedTriangle` on the bored ball at N = 4: the lane, the triangle's chart corners, its reach, and whether a cure exists there.
3. Trace the forced-split fold at N = 5 on the same body: is it the same site, and does it occur without forcing?
4. Finish `sweep` at N = 5, and read all 72 cells of the pole-circle row at N = 6 and 5 (it stops at its first red).
5. The slit band at N ≤ 4 and the split of 0 pieces at N = 3: a test's setup, or a lane's width?
6. Rewrite the two volume rows to what is promised; make the count pins compute from N.

**After round 2 (shown B's round 1 reply):**

**Position: moved again, to a narrower claim, and not met on the value.** Both rules, read the way `[mesh.sizing]` reads a step, give the same answer through one lane: a walked cylinder face needs a piece under a quarter turn, so N = 5 (likely). The other reply's 6 (then 7) rests on a formula that, by reading, applies to no lane as written.

**1. What moves me in the other's reply, and what does not.**
- Moves me: the cone correction. I extend it. For any surface of revolution, with the short side at radius ρ_A, the far corner at radius ρ_C and height Δz above it, and the outward normal there (n_ρ, n_z), the fold comes at cos ψ = −n_z·ρ_A / (Δz·n_ρ − n_z·ρ_C). That is a quarter turn only when n_z = 0, the cylinder (sure, computed). On a cone or torus the angle depends on the geometry and can be small at any N.
- That correction undoes the 6. The cylinder's chart arm lays no rows and so no lattice nodes (`AnalyticRow::lattice_rows`: "With no row there is no lattice node"). No cylinder triangle therefore reaches "`1 + BOUNDARY_CLEARANCE` pieces". The surfaces that do lay nodes (cone, sphere, torus) have no quarter-turn threshold. So "cap × (1 + clearance) under a quarter turn" describes no face (likely; by reading).
- Does not move me: "the first fold that is not the pole defect appears at 5". That fold is under a test-only switch that splits every inside side; a filed row records such forced folds at N = 8 on other bodies.
- The argument that moved me in round 1 (a fold the lane cures is a corrected first guess, not a width) is not answered there. The reply does not mention the cure.

**2. The rule.** I hold the first, and it is the second read correctly. `[mesh.sizing]`: "The step is a first guess, and the certificate decides." "A triangle is not always inside one cell: a point the grid did not place … can join nodes further off. So every triangle is held to its certificate, and where one reads over δ the lane adds a point there and triangulates the face again." "Where there is none [no proof], nothing is owed and nothing is shrunk in its place." "No safety factor."
- So the clause sizes a step from a triangle inside one cell, and leaves the further-reaching boundary triangle to the check and its cure. It asks nothing more of a first guess that is corrected.
- The winding sizes the cap the same way: from a triangle within one piece. Sizing it from the boundary reach is the shrinking the clause declines for steps.

**3. Each lane at N = 5, by reading.**
- Chart arm (`TrimmedFace::attempt`): **cured.** Each folded triangle gets one point inside it (`inside_point`) and the face is rebuilt, up to 32 rounds (`MAX_FOLD_ROUNDS`), then refuses. Cost: one point per fold per round, one rebuild per round. Cylinder: no nodes, so reach is unbounded at every N. Cone: rows graded on faces past a quarter turn (`reach_graded`). Sphere: the winding gives no width.
- Walked cylinder or cone (`walk_face`): **refused at the first fold, no cure.** Every walked triangle lies within one chord of one row (`ruled_walk` module docs). On a cylinder it cannot fold while a piece is under a quarter turn: 86.4° at N = 5 holds, 112.5° at N = 4 does not (sure). This is the one width I can name that a lane cannot cure. A walked cone can fold at any N for some radii; that is a class, not a width.
- Where two patches join (`join::held`): **refused, no cure.** Whether a wide piece is what folds there cannot be read.
- Only a run settles: whether any natural body refuses at N = 5 from `walk_face` or `join::held`, and what the chart arm's cure costs. It would print, per face: the lane, fold rounds, points added; and per refusal: the function that raised it and the folded triangle's chart corners.

**4. Does the N = 5 evidence decide?** No. It is consistent with 5 and proves nothing: one suite, with `sweep` pending. The pending run decides this way:
- For 6: a `FoldedTriangle` at N = 5, absent at 6 and 8, on a body with no forced split, off the pole-circle rows, raised by `walk_face` or `join::held`, or by the chart arm at its budget's end on a cylinder or torus face.
- For 5: no new red beyond the three rows already red at N = 6.

**5. The line I would sign** (its fourth sentence stands only if the trace of the N = 4 refusals confirms the walked lane):

> **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an angular window, in turns: (N + 1)/N², with N = `PIECES_PER_TURN`. N is computed, not chosen: the least count, three or more, whose piece is narrower than every width a lane states it needs, each a named constant beside its lane. A lane states a width where a wider piece gives a wrong mesh or a refusal it cannot cure; a fold it cures with a point is a corrected first guess (`[mesh.sizing]`). One binds: a walked cylinder face's triangle lies within one piece, and is wound into the face at a corner a quarter turn round from a short side (`[mesh.winding]`). Three is the floor: a closed rim has to be a polygon, and a vertex seen at both ends of a period has lattice lines between its copies. N is not a measure of how round a thing looks; the certified mesher has no angular criterion (`[tolerance.chordal]`). Among the widths that keep a whole turn at N pieces, this one puts every whole Nth of a turn furthest from a count's edge, 1/(N + 1) of a piece. It is applied once, in `sizing::turn_step` … (the rest as it stands).

I would add no bullet to `[mesh.winding]`: the quarter turn is the cylinder's fact, and belongs in `walk_face`'s doc.

Your questions, a line each:
- (a) Does a coarse mesh owe anyone a look? Both of us say no.
- (b) Is the cap sized from a triangle within one piece, as a step is from a triangle within one cell, or from a boundary triangle's longer reach?

**6. The split, for you to rule on.** One of us sizes the cap from the furthest a boundary triangle reaches, so that no triangle can fold by construction: 6 today, 7 when the clearance moves. The other sizes it from a triangle within one piece and leaves further-reaching triangles to the fold read and its cure, as `[mesh.sizing]` does for δ: 5, unmoved by the clearance.

**After round 3 (shown B's round 2 reply):**

**1. Met.** We hold one final state:
- **The rule.** A width holds N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure. A fold the lane cures by adding a point is a corrected first guess, as `[mesh.sizing]` treats a step.
- **The width that binds, and where.** The walked lane's quarter turn (`trimmed::walk_face`). Every walked triangle lies within one chord of one row, and on a cylinder it is wound into the face once its third corner is a quarter turn from the opposite chord's middle. The walk refuses that with no cure.
- **The value.** N = 5 expected (likely), computed and not chosen, and unmoved by the boundary clearance. It waits on the traces.
- No split remains for you to rule on. My round 2 question (b), one piece against the boundary reach, is withdrawn: the other designer dropped the boundary reach for the same reason I did.

**2. I would sign the other's README wording as it stands.** The two differ only in sentences. Theirs states the rule and the binding width more plainly than mine, and adds no bullet to `[mesh.winding]`, which I also hold. I checked its one technical sentence ("across a chord a quarter turn wide a triangle on a cylinder can be wound into its face"): it is the limiting case of a short chord at one end and the third corner at the other, and it is correct.

Your questions are then the other's two, which I also sign:
- (a) Is how round a thing looks, at a δ that asks nothing of it, any concern of the certified mesher? Recommendation: no.
- (b) Does a width hold N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure? Recommendation: yes.

</details>

<details><summary>Designer B, for Ev, as written (first report, then each round's reply)</summary>

**Recommendation (likely).** N is not a question of looks, and should not be given a value that is about looks. `[tolerance.chordal]` says the certified tessellator bounds distance and nothing else: "There is no angular-deflection criterion", and a display lane, when one is built, gets its own criterion. A fixed number of pieces per turn that binds only where δ asks for almost nothing *is* an angular-deflection criterion: at N = 8 it caps how far the surface normal turns across a piece at 50.6°. The only reading of N the ratified text allows is the one its doc already claims, **structural**: the fewest pieces a turn for which the mesher's own code is correct. So:

- **Final state.** Each lane that needs angular pieces narrower than some width states that width as a named constant where the lane lives, with the reason in its doc. `PIECES_PER_TURN` is then *computed*: the least N ≥ 3 whose cap (N + 1)/N² of a turn is narrower than every stated width, with a compile-time check. That is `[mesh.sizing]`'s "derived numbers are written as derived". The 3 is the irreducible floor: a closed rim has to be a polygon, and a full revolve's seam must not reach the two-column shape. The cap formula stays as it is, because it already keeps window counts away from round fractions of a turn.
- **The value is whatever that derivation gives.** It is not something you pick. Reading the current tree, I expect 3, 4 or 5 (unsure; see "Owed" below). It is not 8.
- **Do not lift premises just to go coarser.** `[mesh.sizing]` says the mesher "never does something extra to get a less precise mesh on purpose", and "work" there means writing code. So N is the least value the lanes *as written* allow. Nobody should rewrite a lane only to bring N down.

**Premise check.** The question as posed was "is 8 too high?" Underneath it is a defect `[mesh.sizing]` already names: 8 is a number someone typed, not one derived from anything. Its doc says the code assumes "three or more", yet the code breaks at 5 and 4 for reasons nobody wrote down. The measurement shows four things (likely on each):
1. **Tests that assert something the mesher does not promise (sure).** Two rows check what fraction of a thin body's volume the mesh encloses: `snowman::a_cap_thinner_than_delta_encloses_its_volume` (at least 0.5) and `split_rulings::a_shell_thinner_than_delta_meshes_split_or_unsplit` (at most 1). Each row's own doc calls its bound "measured, not a promise", and the mesh README says "δ does not bound volume … a mesh … may enclose nothing". You ratified exactly that on PR 7592: tessellate owes distance and a closed mesh, not volume. At N = 3 the cap encloses 0, which is an allowed answer. These rows hold the mesher to N = 8 without saying so.
2. **A known defect whose reach moves with N (sure).** The sphere with a circle 1e-7 rad from its pole already refuses `FoldedTriangle` at N = 8, at δ 5e-2, 2e-2 and 5e-3 (that row's own doc; it is filed as `the-sphere-arm-triangulates-in-one-affine-image-of-its-chart`). At N = 6 the δ 0.2 case joins those. This says nothing about how low N can go. It is the fold fix's job.
3. **Count pins (sure).** Some rows pin a triangle or column count that spells 8 (for example the football's "seven points, sixteen triangles"). They should compute the count from N, not hold N in place.
4. **Not yet traced (unsure).** The bored ball refusing `FoldedTriangle` at δ 1e9 at N ≤ 5, the slit band laying no lattice at N ≤ 4, and the split making 0 pieces at N = 3. Each is either an assumption a lane makes about piece width that nobody wrote down, or a defect that some other δ or geometry would reach at N = 8 too. No one has read past the panic message.

**What is promised when δ is larger than the body, and to whom.** Every vertex lies on the surface. Every point lies within δ, which says nothing at that δ. The mesh is a closed manifold. Each triangle's winding faces outward and can be resolved above rounding. Volume is not promised: the per-shell sign check runs at export. That is the whole promise for each consumer.
- **STL export:** the same promise. A user who asks for δ larger than their part gets a coarse polygonal solid, and the promise holds.
- **The viewer:** it draws at a δ fitted to a budget of a million triangles. There N almost never binds: at N = 6, 82 of the tour's 83 STLs keep their triangle count. Its scale probe does mesh at δ 1e9, but only to read the body's size and a starting triangle count. Its doc calls that "a starting point, not a bound", and it falls back if the probe refuses. A coarser N under-reads the size by a constant factor. For one circle the read extent is at least 2r·cos(cap/2): 0.90 of the diameter at N = 8, 0.56 at N = 4, 0.17 at N = 3. The measurement then runs finer than it needs to, and nothing becomes wrong (likely).
- **Picking:** picks run against the drawn mesh, so the answer is the viewer's.

**Is a constant count per turn the right shape? Yes (likely).** Once δ asks for nothing, what remains is the code's correctness in chart parameters: windows, copies of a point one period apart, seam columns. Those are angular, so a fixed per-turn floor is the right form for that, and the wrong form for appearance.

**The alternative: keep 8 and give it a reason (defensible, I lean against).** Declare N a deliberate floor on how coarse a picture may get: a cylinder never coarser than an octagon. Pros: coarse previews look nicer, and nothing in the suites moves. Cons: it is an angular-deflection criterion inside the certified promise, so `[tolerance.chordal]` would have to be amended, and appearance belongs to the display lane that clause reserves for it. The viewer never reaches this regime at its budgeted δ, so the criterion buys almost nothing. Both options are easy to reverse: either way it is one constant.

**Ratified text I would change.**
- `crates/mesh/README.md`, "The mesher's other constants", the structural bullet on `MAX_ANGULAR_TURNS`. "derived from `PIECES_PER_TURN` (N = 8) … a polygon of at least eight chords" becomes: N is the least count per turn under which every lane's stated width holds, with those widths listed by name; it is not a measure of appearance, since the certified mesher has no angular criterion (`[tolerance.chordal]`). Provenance: agent-written in `de907b3498b` (2026-12-07, the cap unit), approved in passing on PR 8683. You never chose 8.
- `[tolerance.chordal]` changes only under the alternative.

**Owed before N moves (sure).** Trace each red in item 4 to its cause. For each, either (a) write the width the lane assumes at the lane, as a named constant that feeds the derivation, or (b) file it as a defect, and show it is one by reproducing it at N = 8 at some other δ or geometry. Then rewrite the two volume rows: assert what is promised, plus the per-shell sign check where the export path applies it. Make the count pins compute from N. Finish the runs still pending: `sweep` at N = 5, and the tour at N = 4 and 3. The value then follows, and there is nothing to ratify about it.

**Yours to decide:** whether appearance at very coarse δ is any concern of the certified mesher (my recommendation says no; the alternative says yes). **Not a question:** rewriting the volume rows and count pins, deriving N from the widths the lanes state, and treating the fold refusal as the fold fix's job.

**After round 1 (shown A's first report):**

**Position: moved, and the two reports now agree.** N should be computed from the outward-winding promise and not chosen. That gives **6 today** and **7 when the boundary clearance goes to half a step** (likely). Don't move it until the fold refusals are traced.

**1. What moved me.**
- **The winding argument is right, and I missed it.** Take a cylinder of radius 1 and a triangle with one short side along a circle at azimuth 0 and its third corner at azimuth ψ, height h. The triangle's normal dotted with the outward normal at that third corner is h·cos ψ. So a triangle that reaches a quarter turn round the axis is wound into the face at its far corner, and the fold read refuses it. I checked the cross product (sure).
- **This is a width the promise sets, not a premise of some lane.** That is why my reading of the code found no binding width above 3. The measurement fits it: natural folds appear at N ≤ 4, and the first fold that is not the pole defect appears at 5.
- **What still stands from my first report:** N is structural and is not about looks, since `[tolerance.chordal]` has no angular criterion. The volume rows and count pins are tests of things the mesher does not promise. The pole refusal is the filed defect.
- **What did not move me:** nothing in the other report contradicts mine. It finds the width I said had to be stated.
- **A correction to the other report:** on a cone the same family folds *before* a quarter turn. With slants a < t and half-angle α, the product is zero at cos ψ = a·sin²α / (t − a·cos²α), which is positive. The cone face's row grading (`reach_graded`) covers that case. So the quarter turn is the cylinder's width, and the cone's is handled by grading, not by the cap (likely).

**2. One final state, not two.** In my version each width the code needs is stated where it lives, and N is the least count that satisfies all of them. In the other version N is derived from the winding width alone. The winding width is one of the stated widths, and today it is the one that binds.
- **The winding width:** a triangle beside the boundary reaches `1 + BOUNDARY_CLEARANCE` steps, and that reach must stay under a quarter turn round the axis. It is stated once, beside `[mesh.winding]`.
- **The others** are wider and need only three pieces a turn: a closed rim must be a polygon, and a vertex's copies one period apart need lattice lines between them.
- **Where the winding width is not binding:** the cylinder arm that lays no rows has no bound on reach, and the sphere has no width limit at all. On those the fold read decides, as the certificate does for δ.

**3. Why the reports expected different values.** My 3, 4 or 5 came from reading the code for width assumptions and finding only stale ones. The other report's 6 comes from the promise:
- at N = 6: 70° × 17/16 = 74.4°, under a quarter turn;
- at N = 5: 86.4° × 17/16 = 91.8°, over it.

The trace has to settle one premise: is the README's boundary reach of `1 + BOUNDARY_CLEARANCE` steps the widest reach in azimuth of any triangle that is not on a cone or sphere, in every lane as written? If one fold at N = 6 has a reach under a quarter turn and is not in the sphere-pole class, the derivation is wrong.

**4. Both rules hold, and they agree.**
- Nobody rewrites a lane only to bring N down: `[mesh.sizing]`, in your words on PR 7486.
- N moves by itself when the clearance moves: that is what being derived means. The clearance moves for its own reason (its quality debt), and N follows, from 6 to 7.

**5. What is yours to decide.**
- (a) **Is N's reason the winding?** That is: no triangle reaches a quarter turn round an axis, and N is the least count whose piece times the boundary reach stays under that. This adds a bullet to ratified `[mesh.winding]`, so it needs your sign-off.
- (b) **Does a coarse mesh owe anyone a look?** Saying yes would mean keeping 8 as a display floor, which `[tolerance.chordal]` rules out. Recommendation: no.

The wording I would sign for the README's `MAX_ANGULAR_TURNS` line:

> **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an angular window, in turns: (N + 1)/N² with N = `PIECES_PER_TURN`. N is not chosen. It is the least count at which a triangle beside the boundary, reaching `1 + BOUNDARY_CLEARANCE` pieces, stays under a quarter turn round an axis: past that, a triangle on a cylinder is wound into its face at its far corner (`[mesh.winding]`). Every other width a lane needs is less binding, is named where the lane lives, and needs three pieces a turn (a closed rim is a polygon; a vertex's copies a period apart have lattice lines between them). Among the widths that keep a whole turn at N pieces, this cap puts every whole N-th of a turn 1/(N + 1) of a piece from a count's edge. It says nothing about how a round thing looks: the certified mesher has no angular criterion (`[tolerance.chordal]`). It is applied once, in `sizing::turn_step`.

The bullet I would add to `[mesh.winding]`:

> **The winding bounds a triangle's reach round an axis.** On a cylinder, a triangle with one side along a circle of the surface is wound into the face at a corner a quarter turn or more round the axis from that side. A cone folds sooner, and its rows are graded for it (`trimmed::reach_graded`). The angular cap is sized from this reach. The cap is a first guess; the fold read decides.

`[tolerance.chordal]` is unchanged.

**Confidence:** sure on the cylinder result; likely that the boundary reach is the binding one; likely that the value is 6, provided the traces bear it out.

**After round 2 (shown A's round 1 reply):**

**Position: moved to 5, and met.** I now hold the rule the other report holds: a width holds N up only if a piece wider than it gives a wrong mesh, or a refusal the lane cannot cure. A fold that the lane cures by adding a point does not count. Under that rule my round-1 reason for 6 falls, but a quarter-turn width per piece survives in one lane that cannot cure a fold. That gives **N = 5** (likely). It still waits on the traces below.

**1. What moved me.** The other reply quotes `[mesh.sizing]` against the margin I accepted in round 1. The argument that moved me then, the boundary reach of 1 + clearance steps under a quarter turn, is answered by it. Only the chart lane lays triangles that reach that far, and the chart lane cures folds. Demanding that its worst boundary triangle provably cannot fold is the margin the clause forbids.

**2. The rule I hold, in `[mesh.sizing]`'s words.**
- "The step is a first guess, and the certificate decides … where one reads over δ the lane adds a point there and triangulates the face again. It refuses typed when its round budget ends."
- "Where there is none [no proof that the first guess is never corrected], nothing is owed and nothing is shrunk in its place."
- "No safety factor. A step is never shrunk 'for margin'."

What the clause asks of a first guess that a check later corrects: nothing. The lane corrects it, and the guess is not shrunk ahead of time. The fold read is that kind of check where a lane has a cure. Where a lane has no cure, there is no "decides". The width then becomes a premise of the lane, and it is admitted.

**3. Fact, read in the tree at N = 5 (cap 86.4°).**
- **Chart lane (`trimmed`, lattice and CDT): cured.** A folded triangle is split by a point inside it and the face is rebuilt, up to `MAX_FOLD_ROUNDS` (32) times, on a budget separate from the δ correction. Only at that budget's end does the face refuse `FoldedTriangle`. Boundary triangles that reach 1 + clearance steps (91.8°) live here. What curing them costs at N = 5, in rounds and added points, is not measured.
- **Walked lane (`trimmed::walk_face` over `ruled_walk::Rows::walk`): refused, with no cure.** `row.folded` returns `FoldedTriangle` on the first triangle that folds.
  - The walk keeps every triangle's corners within one chord of one row (the `ruled_walk` module doc, "Why every walked triangle is within δ").
  - On a cylinder of radius 1, take a triangle with chord ends at azimuths 0 and w and its third corner at φ. Its normal dotted with the outward normal at that third corner is h·2·sin(w/2)·cos(φ − w/2). I computed this (sure).
  - So it folds when the third corner is a quarter turn or more from the opposite chord's midpoint. A short chord of one row at one end of the other row's chord, with the third corner at the far end, reaches almost a whole piece.
  - Hence a piece narrower than a quarter turn is exactly what this lane needs (likely). At N = 4 (112.5°) it can fold and refuse; at N = 5 (86.4°) it cannot.
  - On a cone the fold also depends on the frustum's proportions, not only on a fraction of a turn: a shallow frustum folds at small azimuths. No N cures that, so it is not an N premise. Whether `walkable` keeps such faces off the walk I have not checked (unsure).
- **The join (`join::held`): refused, with no cure.** A split piece that folds refuses its face. A piece is part of a side of a triangle the lanes above already laid, so it is no wider than that triangle (likely).
- **Settled only by a run:** whether a natural face at N = 5 ends its fold budget in the chart lane, and at what cost. The run would print every `FoldedTriangle` with its face key and lane, and each face's fold rounds and added points.

**4. The N = 5 evidence.** It does not decide between 5 and 6.
- The volume relation is not a promise of the mesher's.
- The fold appears only under a test-only switch that splits every side inside every face.
- What would restore 6 from the pending `sweep` run at N = 5: a natural `FoldedTriangle` that is new against both main's 27 reds and the N = 6 reds, is not in the sphere-pole class, and traces to either a walked or join face whose pieces are all under a quarter turn, or a chart-lane face at the end of its fold budget.
- Green beyond those sets means 5.

**5. The README line I would sign** (the only clause I would touch):

> **structural:** `MAX_ANGULAR_TURNS` is the widest piece of an angular window, in turns: (N + 1)/N², with N = `PIECES_PER_TURN`. N is computed, not chosen: the least count, three or more, whose piece is narrower than every width a lane states it needs. A lane needs a width when a piece wider than it gives a wrong mesh or a refusal the lane cannot cure; a fold the lane cures by adding a point does not count. Each such width is a named constant beside its lane, with its reason. Today the binding one is the walked lane's quarter turn: a walked triangle's corners lie within one chord, and across a chord a quarter turn wide a triangle on a cylinder can be wound into its face, which the walk refuses. Three is the floor: a closed rim is a polygon, and a vertex seen at both ends of a period has lattice lines between its copies. N says nothing about how round a thing looks; the certified mesher has no angular criterion (`[tolerance.chordal]`). Among the widths that keep a whole turn at N pieces, this cap puts every whole Nth of a turn furthest from a count's edge, 1/(N + 1) of a piece. It is applied once, in `sizing::turn_step` … (the rest as it stands).

The owner's questions:
- (a) Is how round a thing looks, at a δ that asks nothing of it, any concern of the certified mesher? Recommendation: no.
- (b) Does a width hold N up only where a wider piece gives a wrong mesh or a refusal the lane cannot cure? Recommendation: yes.

**6. Met.** Both reports now hold the same rule and expect 5. What separates them is only which site a trace will name, which is not a question for the owner. No split remains to rule on.

**After round 3 (shown A's round 2 reply):**

**1. Met.** We now hold one final state.
- **The rule for which widths count:** a width holds N up only where a wider piece gives a wrong mesh, or a refusal the lane cannot cure. A fold that the lane cures by adding a point is a first guess being corrected, as `[mesh.sizing]` treats a step.
- **The width that binds:** a walked cylinder face (`trimmed::walk_face`) needs each piece under a quarter turn. That lane refuses at the first fold and has no cure.
- **The expected value:** N = 5, and it does not move when the boundary clearance does. This is likely, pending the traces.

Their stated split ("6, then 7" against 5) was written against my round-1 reply. I withdrew 6 in round 2, so nothing remains for you to rule on between us. What remains for you is the two questions both reports already pose: (a) does a coarse mesh owe anyone a look (we both say no), and (b) the rule for which widths count (we both say yes to the cure-based rule).

**2. I would sign the other reply's README line as it stands, in preference to mine.** It names a walked *cylinder* face. Mine said "the walked lane's quarter turn", which overreaches: a walked cone can fold at other angles for some radii, so the cone is a class of faces, not a width. I also agree with their choice to put the quarter turn in `walk_face`'s doc rather than add a bullet to `[mesh.winding]`.

One precision, not an objection. The fold comes at a corner a quarter turn from the midpoint of the opposite side. "From a short side" says the same thing only because that side is short, which is the worst case the sentence means.

</details>

🤖 Generated with [Claude Code](https://claude.com/claude-code)

https://claude.ai/code/session_01BJC3B1cF4p5C8uaoTcK91p
