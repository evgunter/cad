# Review of PR 11970 at 28a61885dc

**Verdict: APPROVE-WITH-FIXES**

No MAJOR. Nothing I drew moved a split's answer, lost a certified box or put a side twice. The fixes asked for are rows (three of my six mutants survive every row), one latent defect in `forms::parting`, and stale prose.

## Claims

1. **Holds (DEMONSTRATED, sure).** Oracle of my own (closed-form faces, points of a circle of radius 2e-3, sides by coordinates; neither `sides_passed` nor the star): 7,796 readings on prisms of lines and arcs (convex, reflex 270° and 300°, straight corners at a tangent arc, cylinder walls bulging out and in, planes holding each edge's tangent at 24 turns, both edges, and random), 608 at a slit's tip and root, 3,708 at a cone's apex (full and five partial turns, three shapes, grazing and edge-holding planes): 0 disagreements. 136 poses refuse `KnifeEdge` (concave grazes), as on main. The oracles go red under my mutant 2 (6,196 / 240 / 300 disagreements). Not covered: spline faces, a cone's rim corners.
2. **Holds on what I drew (DEMONSTRATED, sure).** 9,098 splits through own vertices of 14 prisms and 18 turned bodies (cones and spindles with an apex of three faces, rods, a ring of cone and cylinder walls, a pit), about a third of the parts split again through the cut's own vertices: main and head give the same line for every one (outcome, both volumes to 1e-5), 0 volumes off a Monte Carlo reading of the closed-form solid, 0 panics. 1,056 splits of three lofts: identical, sums hold. `validate_pseudomanifold` on every part: 137 `CensusUndecidable`, the same 137 on main. Not drawn: a pinch, several solids at one vertex, the names of a split document (editor-core).
3. **Holds (DEMONSTRATED for the entries, BY-INSPECTION for the germ, likely).** The apex oracle above; the germ's rule (`crossed`, insert.rs:361) picks the ruling crossed the cut's way, and the splits through an apex in claim 2 have the right volumes. **But see MINOR 2**: nothing fails when the extremal ruling in the plane is withheld from rule (a).
4. **Holds (DEMONSTRATED, sure).** 214,272 poses at each of ε 1e-9, 1e-6, 1.37e-12: bricks of sides 1e-3 to 100, wedges and notches 3 to 1e3 bands wide, L's with a short or long inner side, the plane starting in each face through each edge, tilted by 0 to 1e6 bands three ways. **No pose that main answers is refused or answered otherwise by the head**; the head answers 1,309 / 1,065 / 1,369 more (reflex notches), all with volumes summing to the whole. The lever: `Sweep` at the face's reach from below can read a definite side for a face that lies wholly in the band (a long edge along the plane on a thin face): it is rule (a)'s own lever and the `work/lever` row's defect, inherited and not new (BY-INSPECTION, likely).
5. **No valid solid found that reaches it (BY-INSPECTION, likely).** `Parallel` at a crossing's reach needs `sin·reach < zero`, and a vertex's reach is at least half the face's diameter, so no vertex of that face stands past `K·zero` off the plane: no crossing. The refusal still has no row, as the body says, and `join.rs:660` drops the cause of an unreached face (`map_err(|_| …)`).
6. **Mostly holds; one latent defect (MINOR 1).** 2,916 forms through `parting` at `f64` against a 60-digit derivation (bends 1e-6 to 1e6, rods, a bend of 1e-20 times the other, reversed gradients, nearly equal pairs, reach 0.01, 1, 100): 2,683 held outside the band, 2,663 agree in kind, lines and `over`. 8,748 boxes on the first face's bends (±1e-12, 1e-6, 1e-2 relative): every box that closes has its members' kind and whole record (0 parted). F102 drops a reading that said nothing: fine.
7. **Holds (DEMONSTRATED, sure).** 2,304 boxes on nine poses of my own (a plane turning through either side of a 300° corner and through its middle, moving through the L's inner vertex, along its lid, the corner itself moving, grazing a convex and a concave arc wall, two lengths at once; widths 0 to 1e-7): 554 close on the head, each with its members' whole records at ends, middle and four random members. Every box that main closes the head closes; 6 more close. **The body's one box**: reproduced. Poses 1 to 3 of the row part at ±1e-13 on main and head alike, at `SplitOrderRead::LineOrder` with opposite signs; pose 4 is `SliverSector` on main at every width (enclosure [−2, 2], a drawn direction) and on the head closes at 0 and parts at 1e-13 at the same `LineOrder`. The cause is the row's. By the brief's letter this is a box that closes while a member says otherwise; it is disclosed, is main's defect on three of four poses, and has a row. **I would rank that row above P2**: it is a false certificate, not a refusal (NOTE, sure). Your call whether the brief's rule makes it a MAJOR.
8. **No difference found (DEMONSTRATED, sure; reach of the new path unsure).** A torus ring against six bricks whose face is tangent at the ring's inner vertex, six offsets, six operations in both orders: 216 outcomes identical on main and head; the tangent poses refuse by type (`CurvedBooleanUnsupported`, `CurvedPierceUnsupported`), 34 answer with the right volumes. I found no document that reaches `Parting::Cross` in `passes_across`; only the unit rows do.
9. **Three of six survive.** See MINOR 2 to 4. Red: the starting side of an edge along the plane swapped (7 unit rows, 2 integration rows, my oracles); the determinant's cross term (1 row); the sweep levered at the seam (the strip row).
10. **Holds.** `origin/main` (587d947020) merges clean (no conflict in `.config/nextest.toml`; main moved `chart_region` only). `cargo check --tests` of topo, sweep, editor-core passes; topo's 297 unit rows under `corner_pass forms_ vertex_section splitting:: star:: chord_join plane_side bound_side` and the PR's four integration files pass there.

## MINOR

1. **`parting` at `f64` names a crossing where two nearly equal faces touch** (DEMONSTRATED, sure; latent). Two faces of bend 0.01 on shared axes, one bend greater by 7e-11 (or 1e-9), read 100 out: exactly `Touch` (greatest value 0, least −7e-11), the kernel returns `Cross` with two lines 1.08 rad apart, undiagnosed. `product` (forms.rs:113) sums three terms of 1e-4 that cancel to nothing, and `nearer = product / farther` divides the rounding by 7e-11 and levers it by 5e3. The interval lane stays open there, so no certificate is false. This PR's one caller passes a plane as the second face, where nothing cancels; "a pierce and two vertices read it next" will not. The module doc's "neither's scale is inside a product that is zero by itself" covers a zero by one form, not this.
2. **Nothing fails when an apex's extremal ruling in the plane is not handed to rule (a)** (rules.rs:253, filter made always false; DEMONSTRATED, sure). 297 unit rows, both apex rows of `a_plane_grazing_a_short_ruling…`, and my apex oracle stay green. This is the brief's question "what then says that the plane touches there": no row does.
3. **Nothing fails when `left_between` keeps a side alike with the next edge** (corner_pass.rs:147; DEMONSTRATED, sure). The unit row builds its expectation with `left_between` itself (corner_pass.rs:188), so it cannot see it, and no split outcome moves. Either the trim is not needed or it is unpinned.
4. **Nothing fails when a ray in band of an edge stops counting as inside** (vertex_section.rs:592; DEMONSTRATED, sure). The comment's reason ("the entered face's sine refuses the vertex") is argued and not held by a row.

## NOTE

- `entered_faces` (vertex_section.rs:486) still says `false` for any corner with an edge in the plane, a corner over half a turn among them, whose other ray lies inside the face. Main does the same; the body's "reads whole corners too" does not reach this arm (BY-INSPECTION, likely).
- `parting`'s lines are good to 1e-7 to 7e-6 rad at `f64` in 15 of 910 crossings (sure): fine for a germ.
- Brief: claim 10 expected a conflict in `nextest.toml`; there is none today.
- Body: "Closes `splitdoor/a-face-hinged…`", and the row is still `status: open` with an "Answered" section and no "Done when" (unsure whether closing is the merge's).

## Style

Exercised Q1 to Q8 (a second reader of mine swept Q1, Q2, Q4, Q5 by search; I checked what is starred).

- ★ **Q1, three copies of one sweep** (link/arc.rs:471-483, splitting/neighborhood.rs:406-427, vertex_section.rs:534-552): `(m × d)·n → Way`, already drifted on the lever (face's reach or seam; the arm with a straddle pair; the end's own arm) and on a zero. The `width` closure is the same class. sure.
- ★ **Q1/Q7, `CornerStand` cannot say "crosses along two lines"** (vertex_section.rs:580-596 against corner_pass.rs:46-48): the closure returns `Along(On)` and reports the truth through a captured `crossed` flag. sure.
- ★ **Q3, the `corner_pass` row shares `left_between` with the code** (corner_pass.rs:188); see MINOR 3. Its `stand` is always `Across`. sure.
- ★ **Q2, "an arc between edges lies off the plane"** is three `unreachable!`s held by convention (rules.rs:547, insert.rs:128, 439-446): `entries`, `classes`, `in_plane` are parallel vectors and `PlaneSide` has `On`. likely unreachable today.
- ★ **Q4, stale premises in prose**: star/cut.rs:151-156 ("a sweep under a half-turn (every tangent-plane sector of a star)", "the sector being convex") while the split now hands `germ_line` whole corners; splitting/mod.rs:41, 316-318, 607-609, insert.rs:266, 540, chord_join.rs:3395, vertex_section.rs:167 still say refined, subdivision, sub-sector, duplicate. The sweep fixed the lines that it touched. sure for the text; the lever argument at cut.rs:158-164 for a cut beside a `Between` arc is unsure.
- Q1: link/arc.rs:12-14 says a corner's span between its own edges "is not that" (an arc) where a face touches itself, and `corner_pass` hands `ends_by` a corner all the same. unsure.
- Q1: `corner_turn` (sector_shape.rs:530-544) re-spells `corner_shape`'s one-edge and slit-tip handling; `turn_rung` never returns `Whole`, so `Straight | Whole` at :501 is half dead. likely.
- Q1: an extremal ruling is read through the divider's type (`BoundSupport::Bisector`, neighborhood.rs:362-367) while the module doc says no entry holds one. likely.
- Q3: rule (a), rule (b) and reach rows still build `Star::walk` (rules.rs:1029, 1074; parallel_face_rows.rs:73, 121, with "the wide corner is cut at a divider" as a premise): they pin a star that the split no longer uses. likely.
- Q3: the split's own `sweep` and `width` closures have no unit row; only the L and the strip reach them. likely.
- Q2: rules.rs:206 loops over `rulings`, not `0..n`; a shorter list yields fewer readings silently. likely.
- Q5: rules.rs:504-508 documents `Clear.reach` as the reach from below; at an apex it is `extent`, from above. sure.
- Q7: `rulings` travels beside the star through `apply_rule_a` only to be filtered for `On`, and is read again in `classify`; `corner_width(turn, edges[0].class, || sweep(End::Out))` pairs the own edge's class with the next edge's sweep. unsure.
- Q6: the deviations are scheduled in `a-corner-is-divided…` (its "Done when" covers the dead-code expects and both *Not yet*s). sure.
- Index audit of insert.rs (entry against sector indices): clean. likely.

## Scores

- Idiom and structure: **3**. The core (`sides_passed` on the meeting table) is small and right; around it sit three sweeps, a side channel through `CornerStand`, and parallel index vectors kept apart by variable names.
- Test quality: **3**. The integration rows and the table walk have teeth; three of six mutants survive, one because the oracle shares the function under test.
- Honesty of docs and body: **4**. The body's numbers and its one parting box reproduce as stated, and the missing row is disclosed; the stale sub-sector prose and the over-broad claim in `forms`' docs cost the point.

## Ran, and only read

Ran (opt-level 1, one build at a time): the probes on head and on the merge base 658a3f1cded; the PR's unit rows (297 by filter) and four integration files on main merged in, plain and under each of six mutants (behind an env switch, each alone); `cargo check --tests` of the three crates on the merge. Only read: `line_pairs`, `apex_germ`, `entered_faces`, rule (a)'s apex arm, the design decision, the tracker rows. Not run: sweep's `all` binary, any slow set, editor-core's rows, clippy, the gates. Reds on main too: none met.
