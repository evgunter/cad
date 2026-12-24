
**Verdict: APPROVE-WITH-FIXES.** I found no crossing pair certified on a body that passes tier 3. The fixes are test and wording gaps, plus one changed behaviour the PR body does not state.

Head e27668ba. Line numbers are `crates/topo/src/injective.rs` unless named.

## Findings

**MINOR 1. The embedding rung alone now answers `Embedded` on a slice whose wall runs through its cut; the base refuses or says `Crosses`.** `bows_off` 26029, shared-edge arm 26143. Sure, demonstrated.
- Scratch sweep row: `slice(1e-3)`, `slice(1e-5)` and the tilted-cut slivers, with the cut's plane moved 3, 30 and 300 ε along its normal and every edge left in place, asked through `clearance::embedded` on a `Geometric::fixture`.
- With the reading: `Embedded`, 0 splits, in every such row.
- With the reading switched off: `Refused(Uncertified … Departure)` at 3 and 30 ε, and `Crosses(SideChange)` at 300 ε.
- Tier 3 refuses all of these (`EdgeCertification`: `Escalated` at 3 ε, `ResidualExceeded` from 30 ε), so the gate still refuses.
- This is the documented premise, since a shared edge's position is never read. But it means the rung is no longer a second witness there, and a caller holding only a fixture gets a wrong `Embedded`.
- I did not probe between 0.9 ε (tier 3 passes) and 3 ε. My topo oracle certifies a shared ruling stated 2 ε off the cut when the slope is right-signed.

**MINOR 2. `off_carrier` is asked only when the slope enclosure is wrong-signed** (the `wrong > 0.0` guard, about 26118–26127). Sure, by inspection plus the oracle rows above.
- So "one ε for the pair" holds on the conceded branch only; elsewhere the edge's ε is tier 3's.
- Against a plane it reads the stored curve, not the face's image of the edge (26219 doc). The image-to-curve gap is a second, unmeasured ε. Unsure whether it is reachable.

**MINOR 3. The `Refuse → Split` arm for `Bowed::InSmaller` (26254) is reached by no row.** Sure, demonstrated.
- Traced: topo fast set, the nine sweep PR rows at ε 1e-9, 1e-6 and 1e-12, 48 invalid-body sweep rows, and my 70-cut census. Zero events; every certificate replaced a `Split`.
- Only `bowed_across` unit asserts name `InSmaller(None)`.
- "Always ends, never turns a cheap refusal into budget" is therefore untested in the tree. My fixture halving ended in 2–5 steps, and 1.01 ε through gave `Unread` at once.

**MINOR 4. Guards that survive deletion** (mutants over the 12 topo PR rows, the whole topo fast set, and the nine sweep rows). Sure, demonstrated.
- Tie/slit refusal (26143). The row that names a tie passes without it: class `None` already refuses one-ended reads, and no two-ended row has a tie.
- "Collapsed vertex must be the separator's" (26067). The cone fixture has no collapsed vertex.
- The periodic-`along` sheet check and the non-iso-edge guard on a periodic `along`.
- The nappe clip changes no outcome anywhere.
- The `two &&` hook guard (26249).
- `!classes.is_empty()` is caught only by an unrelated row, `a_wall_and_a_corner_at_a_vertex_mid_circle_certify_under_a_separator_holding_it`.

**MINOR 5. The doc says a shared edge is "one edge of the body ([`Named::Common`])" (25967); the code refuses only `Tie | Slit`.** Sure, demonstrated.
- `NoFacts` and class `None` pass the two-ended read. Requiring a class for it fails the PR's own two-ended rows.
- README and PR body repeat the stronger wording.

**MINOR 6. The PR body misdescribes the two lens rows** (`clearance.rs` 17238, 17337). Sure, demonstrated.
- They certify through the one-ended reading with the lune as the face (cylinder against cylinder, across U). Disabling that reading reds them; disabling the two-ended one does not.
- The body's "convex in z, zero at both ends" account is the other reading. The code comment in `clearance.rs` is right.

**NOTE 7. The "through the cut" unit rows pin arithmetic, not a crossing body.** 56022, 56110. Likely, by inspection.
- `horned_wall`'s edge is a ruling in the chart with an ellipse arc in space, and the 3 ε rows exercise the `δ²/2m` sum.
- Real crossing bodies are covered only indirectly; see the invalid-body rows below.

**NOTE 8. Comment and guard disagree.** "meets three copies at most" (25898) sits over the guard `last - first <= 8.0` (25899). By inspection.

**NOTE 9. The old cone row's name is still cited in open tracker rows** (`work/embed/a-routed-pair-…:36`, `work/green/…:25`). `work.py lint` passes. By inspection.

**What held (all run):**
- Own oracle, cylinder against plane, radii 1e-3 to 1e3, three ε, 3465 asks: no `Off` with true depth above ε when edges are within ε; never `Off` at 1.01 ε or more; no refusal at 0.8 ε or less.
- Torus and sphere caps read by rim alone on both axes.
- The two-ended reading never certified with an unshared far ruling through the cut.
- 17 of 24 mutants are caught by the PR's topo rows, including first-copy-only, closing hull, side flip, depth sum, second ε, crease, `held_to_turns` and far-end cone sign.
- 48 invalid-body sweep rows: 44 pass, 3 pass beyond my 60 s cap (one rerun passes in 32 s with verdicts identical with and without the reading), and 1 is red identically without the reading (`no_body_at_the_crossing_rims_is_told_it_crosses`, the tracker's known row).
- `Off` fired inside five of those rows without changing a verdict; ten mutants over those five changed nothing.
- Census: 70 of 70 tilted cuts split, slowest 0.35 s. With the reading off, φ 2.2 refuses `EmbeddingUncertified`, as claimed.
- Sweep PR rows: 9 of 9 at 1e-9; 8 of 9 red with the reading off. The cone row is red at 1e-6 and 1e-12, as the body says.
- The in-band slice still refuses `WitnessCells`.
- Topo fast set: 5031 of 5032. The one red, `finish::standing_tests::a_finding_stands_as_its_ending_reads`, is red with the reading off too, so it is the base's.

## Ratings

- **Idiom and structure: 4.** One typed `Bowed`/`Ways` pair and total interval paths (NaN falls to refusal); but the bend is spelled twice and `Bowed::InSmaller(Option<Refine>)` is `None` from one maker and `Some` from the other.
- **Test quality: 3.** New rows bite on 17 of 24 mutants, but five guards and the split arm are unpinned and the fixtures are schematic.
- **Honesty of docs and comments: 3.** Limits and leftovers are disclosed and filed; the `Named::Common` claim, the lens-row account and the "three copies" comment are off, and the tier-3 dependence is understated.

## Style

- **Q1, parallel copies. Matters.** `slope_and_bend` (26190) and `curving` (3868) spell the same second derivative of ψ along a chart axis, linear and general arms both; `second_order_edge` (4057) is a third second-order reader. Likely. The class is second-order ψ readings with no shared maker. Test side: the `across` closure and the piece-pair setup are respelled in each new row.
- **Q2, comments doing code's work. Matters.** The `bows_off` doc runs about 75 lines and carries the edge taxonomy as prose (25960–26028), and it has already drifted (finding 5). Sure.
- **Q3, can this test fail.** See findings 3, 4 and 7.
- **Q4, invalidated premises.** `bowed` returns `Certified` before `unread_tangency`, the tied-vertex check and `opens_within_band` run (26249 against 26276), so those refusals no longer apply to pairs it signs. Unsure whether any such pair exists; none in the rows I ran.
- **Q5, promises not kept.** "Has to be `Named::Common`" (finding 5).
- **Q6, deviations scheduled.** Satisfied: the embedgate rows file the cone-at-other-ε and remaining leftovers.
- **Q7, how I would do it.** Measure the shared edge off the carrier always, not only on a wrong-signed slope; that removes finding 1 at the cost of the `off_carrier` call. Likely.
- **Q8, context.** `bows_off` recomputes `face_extent` on every call and calls `named` twice per shared edge, and `bowed` runs on every unparted two-face cell pair. Cost unmeasured beyond the census timing.

**Exercised:** Q1–Q8.

**Not checked:**
- editor-core, mesh, and the slow sets beyond the rows named.
- A build of the base; base comparison was by a runtime off-switch in the PR build.
- Real cone, sphere and torus bodies beyond the PR rows and the invalid-body set.
- The PR body's timing table.
- ε other than 1e-9 for the moved-cut rows and the census.
- The window between 0.9 and 3 ε for tier 3 on a moved cut.
- The commit log, by instruction.

