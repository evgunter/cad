## For Ev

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

## For the orchestrator

**What the measurement owes before N moves** (in order of value):
1. For each `FoldedTriangle` at N = 6, 5 and 4: the folded triangle's three chart points, its reach in azimuth from the middle of the opposite side against a quarter turn, and whether the face is in a filed class. One triangle at N = 6 with reach under a quarter turn, on a face that is not the sphere-pole class, falsifies the derivation.
2. All 72 verdicts of `a_circle_beside_a_pole_meshes_across_the_delta_sweep_where_the_fold_cure_converges` at N = 6. The row panics at its first cell (1e-7, a ∪ b, δ 0.2); cells may also have moved from refuse to mesh, which reads red too.
3. `sweep` at N = 5 (still running when the row was written), and `mesh` + `sweep` at N = 7 if the clearance's move to 1/2 is near.
4. Nothing on the volume rows for N's sake. They belong to the thin-body row: re-baseline, or replace with the per-shell sign check when it lands.

**Arithmetic worth keeping with item 2.** At δ 0.2 on the unit sphere the theorem's own row step is 2·acos(0.9) = 51.7°. The cap at 8 (50.6°) barely binds and the cap at 6 does not, so the big face is meshed at the theorem's step at N = 6. The radius-0.01 circle's chord count is capped at any N (8 chords become 6). The red is as likely the filed defect's map shifting by one column as anything about width.

**Claims I could not check.**
- That the lemma's worst case (a short side along a parallel, third corner a full reach away) actually occurs in each lane. For a general triangle on a cylinder I have no sign-definite formula, only this family.
- Torus faces. The join's own quarter-turn test round the tube suggests the same threshold; not derived.
- The causes of every red. I read only the tests and the code, as instructed.
- The viewer's sentence that nothing subdivides between the body's extent and the probe δ (`scene.rs`, `fit_from_probes`). It holds for circles at any N ≥ 3 (the cap binds from δ = 0.826·r and the extent is at least 1.5·r); unchecked for torus, ellipse and spiric steps.

**Errors or gaps in the brief.**
- "Two sites read a quarter turn" follows the row's review addendum, which names `walk::unwrap_tie` and `walk::band_columns`. `walk.rs` and `curved.rs` are gone on this tree (`loop_polygon` and `repeat_columns` now live in `trimmed.rs`). The row's first-pass table should be marked superseded site by site, not only where the runs differ.
- The brief's "δ so coarse the chordal bound asks for almost nothing" is per feature, not per body (see the premise check). The N = 6 tour count is evidence about this tour's rounds, not about small rounds in general.
- The `[ev]` PR this row plans ("the measured floor and frames at the candidates") would hand Ev a number to pick by eye. Under the recommendation the frames are evidence for question (b) only.

**Defects off the question** (I filed nothing, being read-only; where each belongs):
- `crates/mesh/tests/split_rulings.rs`, `a_shell_thinner_than_delta_meshes_split_or_unsplit`: the upper bound `1 + 1e-9` on mesh volume over body volume is not a relation that holds for a body with a bore. Belongs in the thin-body row's "owed" list.
- `crates/mesh/src/join.rs`, `point_at`'s doc: "the rectangle and walked lanes lay no side wider than a quarter turn (`sizing::MAX_ANGULAR_TURNS` bounds…)" holds only for N ≥ 5 and nothing asserts it. Belongs in this row.
- `crates/mesh/src/trimmed.rs`, `repeat_columns`' doc: "so `nu ≥ 8` and seven columns stand between them" spells 8 in non-test prose; it needs two columns, so any N ≥ 3. Belongs in this row.
- N and `trimmed::BOUNDARY_CLEARANCE` are coupled through the reach and nothing says so. `work/tesslane/the-boundary-clearance-goes-to-half-a-step-with-the-boundary-run-bound.md` should carry a pointer to this row whichever way Ev answers.
- `crates/sweep/tests/spheres_crossing_off_every_edge.rs`: a 72-cell map asserted cell by cell with a panic at the first red cannot report how a sizing change moved it. Collect and report every cell. Belongs in `the-sphere-arm-triangulates-in-one-affine-image-of-its-chart`.

**Provenance checked.**
- "It never does something extra to get a less precise mesh on purpose": commit `24886df455d`, "[ev] mesh sizing: what 'without extra work' means, in Ev's words (PR 7486)".
- "polygon of at least eight chords" in the README: `de907b3498b`, 2026-12-07, the cap PR's agent-written text.
- `[tolerance.chordal]`'s distance-only paragraph: dates from `24e67b85ee8` (2026-08-03, an agent sweep). I did not find Ev's own words for it. Its PR threads were off limits to me, so weigh answer 3's rejection as resting on ratified-by-merge text.

**Assumed.** `BOUNDARY_CLEARANCE` = 1/16 (read in `trimmed.rs`), and the README's "reaches `1 + BOUNDARY_CLEARANCE` steps" taken as a per-axis extent in the chart.

**Files read.** All under `/root/.local/share/cad-work/tesslane-fork8`:
- `docs/prompts/designer.md`, `docs/DESIGN.md` (`[tolerance.chordal]`), `crates/mesh/README.md`
- `work/tesslane/how-few-pieces-a-turn-the-angular-cap-can-allow.md`
- `work/tesslane/a-body-thinner-than-delta-meshes-inside-out-and-nothing-refuses-it.md`
- `work/tesslane/the-sphere-arm-triangulates-in-one-affine-image-of-its-chart.md`
- `work/tesslane/a-side-the-join-could-split-has-a-piece-that-would-fold-or-fall-under-winding-resolution.md`
- `work/tesslane/the-angular-cap-is-a-width-off-the-round-fractions-of-a-turn.md`
- `crates/mesh/src/sizing.rs`, `chart_table.rs`, `join.rs`, `trimmed.rs`, `validate.rs`
- `crates/viewer/src/scene.rs`
- `crates/mesh/tests/split_rulings.rs`, `crates/mesh/tests/the_one_slit_band.rs`
- `crates/sweep/tests/spheres_crossing_off_every_edge.rs`, `crates/sweep/tests/snowman.rs`
