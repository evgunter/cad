# Review of PR 12084 at 9262d48e00d, against f398916ed7e

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR: sound bodies far thicker than the band, which main builds, are refused. The rule and its arithmetic hold up. The fault is in `wound_run`, and it falsifies claims 3 and 4.

## Findings

**MAJOR 1. A face bounded by one closed spline loop with a narrow waist reads no run, and its body is refused.** DEMONSTRATED (refusals); cause BY INSPECTION.
- Where: `wound_run`, `crates/geom-brep/src/extent.rs:2704-2738`, the subtraction at :2732; used at `crates/topo/src/wedge_reach.rs:687-729`.
- Input: a ball of radius 1 and a rod of radius 0.5, the rod's side breaking out through the ball's surface by `d`. `subtract` and `intersect` both refuse on the head. Main builds them, and their volumes compute.

| ε | `d` that main builds and the head refuses | builds on both |
|---|---|---|
| 1e-6 | 12 ε, 100 ε, 1,000 ε (1 mm) | 10 mm and more |
| 1e-9 | 12 ε to 1,000,000 ε (1 mm) | not reached (timed out) |

- Same in a second pose (turned and moved), except where main refuses that pose too (`d` = 12 ε). One 1e-9 "moved I" row at 1 mm was cut off by my timeout. Ball 1 / rod 0.3 refuses for 12–100 ε. Ball 0.5 / rod 0.3 refuses for `subtract` alone: 30 and 100 ε in the first grid, 100 ε in the second; 1,000 ε builds.
- Refusal: `SliverDihedral { check: Dihedral }`, predicate `WedgeRead::Parting`, margin `0.0`, or an enclosure from about 1e-19 to infinity. That is a run read as zero.
- Why: the ball's face is bounded by one edge, so its stations all lie on the carrier and read no run; only `wound_run` can answer. For a carrier that is not a centred oval it cuts the loop in 64 and subtracts half of each piece's length bound from the piece's distance to the line. A loop pinched to a half-waist under about 1/128 of its length so reads nothing. Here the half-waist is about `sqrt(2d)`, 0.045 m at 1 mm. That limit is a proportion of the shape and does not shrink with ε, so the refused range in ε grows as ε falls.
- By the rule's own means `sin²θ/2κ` is about `d` at the waist, so each edge at 100 ε and over is a crease well past the band.
- Class: any face whose only boundary is the edge itself, on a spline carrier, with a waist or a long thin shape. No row covers a waisted loop.

**MINOR 1. Edges that main marks `Crease` are now left unmarked, and nothing is said.** DEMONSTRATED. Falsifies claim 5 as worded.
- Ball 0.5 less rod 1, the ball standing 12 ε proud (a lens 12 ε thick): main `Crease(Convex)`, head no class, the body finishes. Same for balls of 0.3 in rods of 1 and 0.5, and in a random pair at 1e-6 (8.6 ε offset).
- The PR says such an edge "is left unmarked as on main". On main these were marked. The README's *Not yet* covers the state, but not that the set grew. A reader that needs a class now finds none.

**MINOR 2. Refusals for thickness or width are worded as something else** (claim 9). DEMONSTRATED for the crease and the round slab, BY INSPECTION for the cusp.
- A crease refused on `Parting` says "the angle between two faces at an edge is undecided (a sliver)", with the recourse "so the faces meet either clearly creased or clearly smooth" (`WEDGE`, `crates/topo/src/validate.rs:3653`). In MAJOR 1 the angle is not the trouble. For a strip under 10 ε at a right angle it is the width.
- A cusp or slit too thin comes out of `end_is_thick` as `WedgeRung::End` (`crates/geom-brep/src/edge_wedge.rs:1780`), which becomes `MaterialSide` (`validate.rs:3568`): "which side … could not be read consistently", ending `End::Defect` (:3645) under a comment that no margin gives a size. The cause is `WedgeRead::Thickness`, which has a margin and a recourse.
- A round slab exactly 10 ε thick refuses in `extrude` with "meet the same way along all of it … no reading of the whole edge decides", margin 9.977e-6. Nothing says the slab is thin.

**MINOR 3. Three pieces of the new rule have weak or no guards.** DEMONSTRATED by mutant.
- *Sheets may pass each other* (`SheetsPass` always Ok, `edge_wedge.rs:2309-2317`): 246 of 246 `geom-brep` rows matching `edge_wedge|parting|reach|held_contact` stay green. In 107 `sweep` rows only `bisector_nodes::a_rim_near_a_node_answers_alike_in_either_operand_order` goes red, which is about operand order. No row names this half of the rule. I did not rerun that row on the clean head; the body reports the fast set green.
- *Arcs walked backward* (`wedge_reach.rs:705`, every arc taken forward): 328 `topo` lib rows and the 10 rows of `a_discs_run_is_its_radius` and `an_edge_is_legal_where_its_faces_part` stay green. A loop out and back would then sum to a turn, which is the unsafe direction.
- *Every cusp is thick* (`end_is_thick` always Ok): green in the same `geom-brep` and `topo` filters. `tier3_tests` looks as though it catches this, but I could not run it (below).
- Caught: dropping the run from `HeldReach`, and dropping the height from `Stands`, one row each.

**MINOR 4. Text that still states the old reading** (claim 10). BY INSPECTION.
- `validate.rs:7865-7870` (check 4): only agreeing normals excuse an undecided class, and the lever is "how far the farther face runs". A folded edge is excused too now, and the crease is read over the shorter run.
- `validate.rs` ~1500 (`SliverDihedral`): "any other must classify definitely, never sliver". `TransverseNotIntrinsic`, just below, has the same gap.
- `crates/geom-brep/src/dihedral.rs:63, 478`: the reach described as the farther face's for tier 3's check 4.
- `WedgeCheck::Dihedral` and `MaterialSide` (`validate.rs` ~3518-3533) do not say they now carry width and thickness.

**MINOR 5. A test's contract was dropped.** BY INSPECTION. `a_question_answered_in_halves_is_recorded_once` is deleted from `edge_wedge.rs`. The production doc still states the contract (:1731-1734), and I found no other row that names `RunsOn` on the record. The deletion is not in the body.

**NOTES**
- `EdgeReach::wound_run` gives up on any face with a second loop, a lone vertex included. The winding argument would hold for the turns summed over all loops. My public-door tries (a post, a touch, a hole) were refused by the Boolean on main too, so no body was shown to move. Same family as MAJOR 1.
- At walk level, 72 of about 120,000 random asks at ε = 1e-6 are refused though 10 to 65 ε thick, all at the span rung between two walls bending almost alike. `crease_arm_over` (`edge_wedge.rs:1915`) sums the two faces' bends where the stations use the relative bend. All 248 crescents I extruded gave the same outcome on both sides (246 built), so I found no body for it.
- Crescents up to about 40 ε thick go from `Crease` to `Folded`. The rule allows it. A fillet reads `topo::edge_wedge` and wants a crease, so it should now refuse there; I did not run one. The body does not say so.
- `end_is_thick` holds the edge's own curvature constant over the run, so beside a spline wall that bends and then runs parallel the thickness is overstated. Main passes such a cusp too.
- `sharpest_bend_along` is titled "from above" but is no bound for a spindle stretch that reaches an apex. Its doc says so further down.
- `ReadRun::stand`'s doc allows negative values; `topo`'s folds from zero and never gives one.
- Public `geom_brep::wound_run` panics on an empty `arcs` (`middle_line`, `points[0]`).
- `a_sliver_corner…` in `topo` loosened from "all findings, exactly two" to `any`.

## Claim by claim

1. **Held for what I tried.** About 360,000 random line-edge walks between planes and cylinders at three ε, against the true gap: none under the band, or passing by more than ε, was called legal. The blade grid, lenses, slabs, slits and 1,914 random Boolean pairs had no thin body newly accepted.
2. **Held with its stated gap.** `Stands` rests on two independent greatest heights, as the README's *Not yet* says. I found no bad body through it that main refused.
3. **Falsified on the short side** (MAJOR 1). Not longer than the face goes: the winding argument is sound by hand.
4. **Falsified** (MAJOR 1). Extruded prisms, lenses, crescents, blades and slits held at all three ε. Revolved lenses and one dimpled ring held where tried.
5. **Falsified as worded** (MINOR 1).
6. **Held.** Read through; the mutant is caught.
7. **Held for the values.** `Lever::within_bend`, the bend bound and the cone, tube and cylinder forms are right by hand, and the walk oracle agrees at `f64`. `Interval` was read, not run. "No duplicate formula" does not hold: see Style 1.
8. **Partly checked.** The listed readers do ask something else. I did not match `crease_run::changes_along`, `copy_out` or the blend surgery's reader against the lists.
9. **Falsified** (MINOR 2).
10. **Mostly held.** README and rows are accurate; MINOR 4 is the remainder.

## Deviations

- From the rule: a face's run is to be how far it goes; MAJOR 1 reads none for a wide face. Not reported.
- From the body: "Built and now refuse, all with less than 10 ε of material" is false (MAJOR 1). "Left unmarked as on main" is false for some edges (MINOR 1). The `Crease` to `Folded` move for thin crescents and the deleted record row are not mentioned.
- Reported and as described: slabs at exactly 10 ε, blades that now build, the *Not yet* rows.

## Style

Exercised: Q1, Q2, Q4, Q7. The two that matter most are 1 and 2.

1. **Q1, the bend bound is written three times.** `parting.rs:91` (`bend_across`), `contact.rs:403` (`cylinders_bend`), and `FoldRead::at`'s `spread` (`edge_wedge.rs:2237`) each state `|k1 − k2| + sin²θ·K` or its second term. The parting is also spelled out again for the quote in `parting::parts`. A correction to one, such as the factor the body mentions, has to find the others. Class: one formula, several homes. **sure**
2. **Q7, `parts_over` tries a wide grid.** `edge_wedge.rs:1941-2036` with `Part::ALL` (:2053) runs seven parts by cuts by two ends, then halves. `drift` is built inside the attempt, so it is worked out again for each. The order matters, and only a comment says why. A reader must hold all of it to know what one refusal means. **likely**
3. **Q1, three walkers that carry a span or halve it.** `covers` (:1422), `agrees_over` (:1843) and `parts_over` (:1941) share budget, depth, midpoint and recursion, and `runs_on_in_turn` (:2370) and `parts_in_turn` (:2075) are near twins. The new pair repeats a shape already there. **likely**
4. **Q4, names that say half.** `EdgeAtRest::Open(parts)` (`crates/topo/src/edge_wedge.rs`) and `keep_open` (`rest_facts.rs:469`) hold both open and folded edges, while `EdgeClass` uses `Open` for one of the two. **sure**
5. **Q7, `ReadRun` is a trait with one production source.** `reach.rs:63`: `EdgeReach` implements it, and `CoverWatch` and `TangentFree` forward it. It breaks a crate boundary, which may be reason enough. **unsure**
6. **Q2, long arguments in comments.** `sharpest_bend_along` (`curvature_arm.rs:230-246`) opens with a claim and withdraws part of it a paragraph later. The module doc of `contact_certificate.rs` has an unwrapped line at :10. **likely**

## Rubric

- **Idiom and structure: 3.** Typed parts, one lever type and the reader doors are used well; the repeated bound and walkers count against it.
- **Test quality: 3.** Good thickness rows on both sides of the band, but no waisted loop, no row for sheets that pass, and backward arcs unguarded.
- **Doc and comment honesty: 4.** Gaps are marked beside the rule and the body is candid; two of its statements are false and check 4's own doc is stale.

## What I ran

- One probe program built on head and base through public doors, ε at 1e-6, 1e-9 and 1.37e-12: circular segments and lenses (192 lines), blades and slits (768 to 960 a run), crescents (248). Near-tangent ball and rod grids at 1e-6 and 1e-9.
- Random near-tangent Booleans: 1,914 pairs compared on both sides (some with an operand refused). No body went from built to refused in them; the fault came from following up one lost class.
- Five mutants, as above. The worktree is restored and clean, and the target directory is deleted.
- **Failed:** `topo`'s lib tests under two mutants (sheets pass, `tier3_tests` for the cusp) did not compile. In the one case whose log I read, the compiler was killed with SIGKILL; I take it for memory.
- **Cut short:** three 1.37e-12 fuzz runs (127, 110 and 77 of 160), and the last ball and rod rows at 1e-9.
- **Not run:** the existing suites whole, hosted CI, slow sets, `Interval` probes, lofts, blends and mirrored bodies. Not read in full: the tail of `bool5r2_wedge_reach.rs`, DESIGN `[edges]` and `[topology.conventions]`, geom-brep README C2 and C7.
- **Glimpsed:** a process listing showed the target path of another review of this unit (`review-12084`) and a test binary's name. I opened nothing of it.

The probe is `main.rs` in my private directory (mode `neck2` for MAJOR 1); outputs are `m.H.*` (head) and `m.B.*` (base).
