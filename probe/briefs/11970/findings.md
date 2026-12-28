# PR 11970: the two reviews at 28a61885dc5, and what is done with them

Report A and report B stand below, whole but for the lines that name a branch. Their probes: `review/whole-corners-1` at bc01a577a11c7536451a72c1cabfbef28b16078f and `review/whole-corners-2` at e903e531e0ca90ca700e112a1f3c51a9fa22396c (`probe/review-11970-whole-corners-2/`).

# Decisions of the orchestrator

**Two MAJORs, both by report A alone.** B drew 214,272 slabs with sides of 1e-3 to 100 and met none of A's 38: its slabs are bricks, wedges, notches and L's, and A's has a short side at an acute bearing in a convex corner.

1. **A's M1, `Sweep` reads a side that no point is on.** TAKEN, with the cure that is written already: a corner's width is asked first, then an On edge's bearing at the sweep's reach. `EdgeSide` says in its type what it is (`Off(side)` or `Held(..)`, in the plane over its own length). A's red row comes in as it is. The 209 that the join leaves are refused naming the vertex, asked only after the join has failed.
2. **A's M2, two cone rows red at 1e-6.** TAKEN as a finding, and traced: the reading at the seam's foot is main's fault (an edge whose tangent rises, and which bends back under the plane within the band). No answer is lost, the refusal changes its word. So: here the pin takes the new word at 1e-6, the old row in `work/splitdoor` is rewritten with the trace (P1 M), and the word that a user reads is no kernel fault if two or three functions can carry the vertex. The cure is a PR of its own, stacked on this one.
3. **`forms::parting` for two bent walls** (A m1, A Q7, B MINOR 1). TAKEN: the reading of two bent walls leaves this PR with its dead fields and rows, and comes back with the pierce, read without the cancelled product. Both reports' poses go into the row that asks for it (A: two rods of one radius a small turn apart; B: bends 0.01 and 0.01 + 7e-11, 100 out). What stays, a wall against its own tangent plane, says in its doc that this is all it reads.
4. **Mutants that survive.** TAKEN, each with a row seen red:
   - a horn passes a side (A 2): a horn whose extra side is not stripped after;
   - `left_between` keeps a last side like the next edge's (A 3, B MINOR 3, B Q3): the oracle writes its expected list by hand. B asks whether the trim is needed at all, as no split moves: if no caller can tell, the trim goes and not the mutant;
   - an in-band ray counted as outside (A 7, B MINOR 4), with A's n1 beside it: the comment argues from the sine at another reach than the ray was read at. Either both are read at one reach, or the comment says what happens where they differ, with the pose;
   - rule (a) not handed the extremal rulings (A 9, B MINOR 2): a pose in which nothing else reads the touch, and the row checks the SITE of the refusal. If there is no such pose, the filter goes;
   - `line_pairs` on a face along the plane (A 8): disclosed, stays so.
5. **`star::germ_line`'s argument** (A m3, B Q4). TAKEN: the doc says what holds for whole corners. A's case, all edges short and On, gets one pose now that M1's cure is in; refusing there is right only if the refusal is in band.
6. **`entered_faces` still says no for a corner with an edge in the plane** (B's first NOTE). TAKEN: by run, a corner over half a turn whose one edge lies in the plane and whose ray lies inside. If a Boolean loses by it, a row in `work/boxfinish` (main has it too), and the body's "reads whole corners too" is held to what it reaches.
7. **The four poses that part on the conic's branch cut** (B claim 7, NOTE). No false certificate: a box whose record differs from its members' is refused as `Parted`. But it is refused at every width, and a section that crosses the cut is a common pose with a wall that is turned from its start. The row goes to **P1**, cost E as it stands. Not in this PR.
8. **The closed row** (A m4, B's last NOTE): `work/splitdoor/a-face-hinged-…` is closed in the diff with `pr: 11970`.
9. **A's n2** (seeds 95 and 114, `PlacementRead::ChartPlacement` signs, main too): a P2 row with the two seeds, unless one stands already.
10. **The body**: "No split's answer moves but where the body says so" is written again after the cure, with the counts of the head as it is then; 90 of the 112 hinge poses answer (64 on main).

**Style.** TAKEN: two sweeps and two stands (A Q1, B Q1): one function for `(m × d)·n` with its reach handed in, and one sentence where the two reaches differ and why; the closure that returns `Along(On)` and says the truth through a captured flag (B): the type gets the case "crosses along two lines"; `BoundSupport::Bisector` for an extremal ruling (A Q5, B Q1): its own name; the clash with `geom_brep::parting` (A); `rules.rs:206` walks its rulings by a zip that must be as long (B); `Clear.reach` documented as from below where it is from above at an apex (B); prose about the divided star under `splitting/` and at `vertex_section.rs:167` (A Q4, B Q4), by search over the crate and not only the lines named; the cause that `line_pairs` drops (A, B claim 5): kept, or a line why not; the module docs' length (A Q2): what this PR added.
LEFT to the author, with a line for each that stays: `entries` beside `classes` and `in_plane`, and the three `unreachable!`s that rest on them (B Q2: a type that holds an edge's side only for an edge would take them away); `rulings` beside the star (A Q7, B Q7); `corner_turn` beside `corner_shape` (B Q1).
WITH THE NEXT PARTS: rows that still build `Star::walk` (B Q3) go with it; `link/arc.rs:12-14` on a face that touches itself (B Q1) is PR 11904's ground.

**After the fix pass**: A's 5,388 slabs and B's 214,272 poses at three ε, main against the head, 0 lost; both reports' splits by volume; A's slow rows and the slow set of `topo` and `sweep` hosted, each red by its words; main merged in, clippy with all targets, the gates with `GATE_BASE`. Then my read. No further review: the cure is of the unit's own reading and is counted against both reviewers' generators.

---

# Report A


**Verdict: NOT-MERGEABLE-AS-IS**, for two MAJORs that both look small to repair. Away from the band I found no wrong side, body, record or name, and boxes only gained.

## MAJOR

**M1. `Sweep` reads a definite side that no point of the corner is on.** DEMONSTRATED, sure.
- `splitting/neighborhood.rs`, `corner_passes`' `sweep`, through `corner_pass::sides_passed`.
- Pose: a prism 1 high over (0,0) (-20,-4) (-8,-18) (-0.02,-0.1), plane through (0,0,1), normal (0, 3ε, 1). Main: whole below, exact, valid. Head: `Join(DegenerateSection)`, and `Finish(SlitUnplaced)` by the reversed normal. The same at ε 1e-9, 1e-6 and 1.37e-12.
- The entries at (0,0,1) hold a `Between: Above` in a corner of about 67° that lies wholly below.
- Cause: a 0.1 side reads On by its far vertex at any bearing. The table takes it as lying along the plane's line, and the face's reach (about 20) makes its sweep definite.
- Drawn: 5,388 slabs with a short side beside long ones. 2,593 that main refused now answer, all right. 38 that main answers right are refused (33 SliverSector, 3 DegenerateSection, 2 SlitUnplaced). No wrong body there, nor in 27,000 more on the head alone.
- A box of zero width on the pose closes on main as whole below, and on the head as the refusal. At any real width both stay open.
- So the body's "No split's answer moves but where the body says so" is false.
- Red row: `topo/tests/a_short_side_whose_far_corner_is_on_the_plane_is_no_line_of_it.rs`.

**M2. Two committed rows go red at ε 1e-6.** DEMONSTRATED, sure.
- `sweep::all a_plane_through_a_cones_apex::a_plane_through_a_{30,45}_degree_cones_apex_cuts_its_closed_forms`. Main is green at 1e-6; the head is red, and red merged with today's main. Both are green at 1e-9 and 1.37e-12.
- They are in the slow set. The body says that set has not run, but not that it is red.
- Pose: the seam ruling held, turned 1e-3. `Reduce(ConsecutiveOnSectors)` became `Join(UnpairedCrossings { crossings: 1 })`.
- The apex now reads right (all Below), so the lone crossing comes from elsewhere on the wall. I did not trace it. The mirrored pose, at azimuth π, now answers whole.
- Stale with it: `splitdoor/a-plane-a-milliradian-off-a-cones-seam-through-its-apex-refuses-consecutive-ons-at-1e-6`, title and text.

## MINOR

**m1. `forms::parting` misreads two walls of nearly equal bends.** DEMONSTRATED on the real function, sure.
- Two rods of one radius with axes a small turn apart always cross. Out of 300 draws each it said:

| radius | turn | apart at the arm | Clear | Touch | Cross | refused |
|---|---|---|---|---|---|---|
| 10 | 1e-8 | 5e-8 m | 14 | 3 | 265 | 18 |
| 100 | 3e-9 | 1.5e-7 m | 125 | 1 | 172 | 2 |
| 1000 | 1e-8 | 5e-6 m | 8 | 1 | 291 | 0 |
| 1000 | 3e-9 | 1.5e-6 m | 117 | 3 | 179 | 1 |

- `product` (forms.rs:108) cancels at the square of the bends, and `product / farther` (:157) magnifies what is left. In my port, the plain difference `2·mean − farther` had the right sign in all of these.
- Not reachable today: the one caller passes `FaceBend::Plane`. The pierce and two vertices are to call it next.
- Red row: `link::forms_rows::review_two_rods_of_one_radius_a_small_turn_apart_cross`.

**m2. Mutants that survive.** Eleven of mine, each alone, on 92 unit rows and 10 integration rows. Red: 1, 4, 5, 6, 10, 11. Green:
- 2: a horn passes a side. The row that claims it uses edges `[Above, Below]`, where the extra side is stripped anyway. sure
- 3: `left_between` keeps a last side like the next edge's. The oracle row calls `left_between` for its expected value too (corner_pass.rs:188), so it cannot see it. sure
- 7: an in-band ray counts as outside (`vertex_section`). No row. sure
- 8: `line_pairs` pairs nothing on a face along the plane. The body discloses this one.
- 9: rule (a) is not handed the extremal rulings. The pit's row stays green, since the knife edge is then found at the rim and the row does not check the site. sure

**m3. `star::germ_line`'s argument is no longer true, and was left** (star/cut.rs:151-165). BY-INSPECTION, sure of the text, unsure of an effect. It rests on every sector being under half a turn, and on a cut sector having an edge definitely off the plane at `span`. An undivided corner breaks both. Where all its edges are short and On, the line would be levered at their length, and could refuse as `NoLine`. I found no pose.

**m4. The body says that it closes `splitdoor/a-face-hinged-on-...`**, but the row is still `status: open` at the head. sure

## NOTE

- **n1.** `vertex_section.rs:588` says that an in-band ray may count as inside because the sine then refuses. `Along` is read at the corner's arm and the sine at the face's reach, so a face ten or more times longer than the corner can read its sine definite and not refuse. It then errs to the stricter side. BY-INSPECTION, likely.
- **n2.** Seeds 95 and 114 part from their members with nothing open, on `PlacementRead::ChartPlacement` signs, 114 at zero width too. A few others refuse `ResultNotAtRest` over a box where each member builds. Main does the same on all. I did not find the exact pose filed.

## Claims

1. **Holds away from the band.** Circle points, each in the face by the solid's membership: about 25,000 corners on planes, cylinders and cones, convex, straight, reflex and at an apex. The differences I ran down were the oracle's own (solids that touch there). Not exercised: spline faces, two corners of one face at a vertex, and true slit tips. False in the band (M1).
2. **Holds on what I drew, false on M1 and M2.** 6,567 splits alike, re-splits included: 5,820 at 1e-9, 533 at 1e-6, 214 at 1.37e-12. Prisms, turned bodies, lofts, Booleans, touching boxes. No wrong volume against membership, except lofts, which had only main to compare with. Names compared on 452 as `SplitNaming`, all alike; the editor's names were not.
3. **Holds**: 2,160 apex poses. None lost, 50 more answer, volumes add up.
4. **False**: M1.
5. **No pose found**, in over 32,000 near-level splits at `f64`. The argument reads sound to me, not proven. Over a box: only the general draws.
6. **The derivation holds** for the two extremes, the lines and the F102 bound, by reading and an `f64` port, not 50 digits. The arithmetic does not (m1). Not run: a reversed gradient, and bends over 1e-6 to 1e6.
7. **Holds**: 327 poses at seven widths, whole records at four members. Many go from open to closed; none goes from closed to open or to parting. I did not re-run the body's conic pose.
8. **No Boolean reached it.** 243 operations of a ring and a plate tangent to it refuse alike on both, all typed.
9. See m2.
10. **Compiles on today's main**: topo, sweep and editor-core with their tests. The unit rows are green there at all three ε, the integration rows all but M2's.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7, Q8. The first three matter most.
- **Q4/Q7, `EdgeSide::along` means two things** (plane_side.rs). It is set where an edge's far end is in the band, and read as "its tangent lies along the plane's line". M1 is the gap between them, and nothing in the type or its doc says so. sure
- **Q1, two `sweep`s and two `stand`s** (neighborhood.rs:406, vertex_section.rs:534). One question of one corner, levered at the face's reach in one and at the corner's arm in the other, under different names. Neither says why they differ, and they can answer differently. sure
- **Q7, `forms::parting` is built ahead of its use.** Two dead fields under `expect(dead_code)`, and a second face that is always a plane. The unused half is the half that m1 breaks. likely
- **Q4, text that still describes the divided star**: splitting/mod.rs step 4 ("refined against the plane"), `NullEdgeRecord::dangling` ("subdivision entries"), `SliverSector` ("the bisector side"), `ApexSection` and insert.rs:267 ("sub-sector"), vertex_section.rs `VertexRefusal::Star` ("its refinement"), rules.rs' "cap-bisector". The class is prose about dividers under `splitting/`. sure
- **Q1, a name clash**: `forms::parting` calls `geom_brep::parting`, another thing, in its own body. sure
- **Q7, `rulings` goes to rule (a) beside the star** as a parallel array joined by index. It belongs to the sector. likely
- **Q7, `line_pairs` drops the reason** that a face has no reach (`map_err(|_| ...)`). likely
- **Q5, apex rulings are read through `BoundSupport::Bisector`**, though the module says no direction is drawn there. unsure
- **Q2, module docs argue at length** in rules.rs and vertex_section.rs. Mostly old, and this PR adds to both. unsure

## Scores

- Idiom and structure: **4**. One reader and one table replace the dividers; `along` and the two sweeps hold it back.
- Test quality: **3**. Strong oracles for the table and for `parting`, but one is circular and four undisclosed mutants survive.
- Honesty of the docs and the body: **4**. Limits are disclosed well, but "no split's answer moves" and "closes" are not right.

## Ran, and only read

**Ran**: my own crate against main (658a3f1cde) and the head; topo's rows for the split, section, star, forms and corner_pass (fuzz rows skipped); five integration files, on the merge with main at 71bb90b4ad. topo's test binary was built there with my mutants behind a switch, off by default.
**Not run**: whole suites, the slow sets, clippy, the gates, timings, `split_tangent_edge_curved`.
**Only read**: the design decision, DESIGN and ERROR-DESIGN in part, the README and audit diffs, `ends_by`.

---

# Report B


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
