
## # Review: PR 9120

# Review: PR 9120 `embed/widths-as-signs` @ `3b6b60477e` vs main `c5f57c3545` (full: claims + style)

**Verdict: APPROVE-WITH-FIXES.** No MAJOR. Every sign I checked proves its fact; no body that is not valid read `Embedded`; no body moved verdict against main. The fixes are claims and docs that are false on this head/base, and rows whose stated red condition a built mutant does not produce.

Probe branch: `embed/widths-as-signs-review-ad2f82` @ `402dd44869` (no PR). Hosted CI on the reviewed SHA checked: `gate ok`, `test (kernel)`, `lint`, `slow set` = success; `demos (tour…)`, `interval` = skipped by the change filter.

## Findings

**MINOR 1 — the PR's one "newly certifies" pair already certifies on the base (doc/claim; DEMONSTRATED).** `leaning_turn(-tan(3e-5°))` filleted at `D`, both orders, door asked of the whole body and of scope `[2v1, 9v1]`:
- main `c5f57c3545`: whole `Refused(Uncertified{2v1,12v1, Edge(20v1), Departure})` (discharged 505, certified 57); pair `2v1×9v1` **Embedded** (candidates 3, discharged 13, certified 6).
- head: same verdicts; whole 490/52; pair identical 3/13/6.
- head with each lever restored singly (`leaving`, `leaves_curve`, `leaves_line`, `pvc`, cap, strip end, `ray`, `monotone`): pair still Embedded; `leavesline:lever` reproduces main's whole-body receipt exactly (505/57).
So "`2v1`×`9v1` Refused at edge `21v1` → Embedded" and "the fillet corner's circle was refused only by `leaves_line`'s lever" (PR body, unit row, brief claim 4) hold on `baf615aee` at most, not on the base this merges. Only a receipt moves. By my measure the pair is valid there: plane `y=0` and cylinder (axis −x, r 0.1) are tangent along line `21v1` (`z=0.9`), plane face at `z≤0.9`, cylinder face at `z≥0.9`, parted at first order across `z=0.9`; at the corner the 5.24e-7-rad arc `20v1` (5.2e-8 m ≈ 5.2·Kε long) leaves the line at a right angle, rate 0.1 m/rad.

**MINOR 2 — docs still describe the lever that is gone (doc only; BY-INSPECTION, sure). Claim 10 falsified.**
- `injective.rs:2543-2548` (`PIECES`): "the width two margins are levered at: `monotone_run` … `leaves_line` … so a longer edge or a different count moves what those two decide".
- `injective.rs:7949-7956` (`SELF_INTERSECTION_COLUMN`): "advance … times the chart's speed … metres".
- `injective.rs:10295-10302` (`SELF_INTERSECTION_CORNER_DEPARTS`): "times the extent it is read over and the chart's speed … metres".
- `injective.rs:326-328` (`SELF_INTERSECTION_MONOTONE`): "…metres".
- `docs/predicate-dimension-audit.md:820, 821, 832` (and 825 for the corner): unit column `m`, "Levered at an extent of the engine's own subdivision"; rows 823/826 show the sign form (`sign (Margin::sign_of under Band::enclosure_sign)`). The PR touches no file under `docs/`.

**MINOR 3 — two re-stated rows' new must-refuse legs do not pin the sign their docs say (test gap; DEMONSTRATED by mutant).**
- `a_cap_lean_inside_the_band_is_read_by_its_side` (26017): doc "Red if … a lean holding zero is read as a side". Green under `cap:zero` (enclosure holding zero taken positive) and under `cap:abs` (any decided sign taken positive). Its `-0.05Kε` leg is refused by something other than the cap's sign.
- `an_end_narrower_than_the_band_is_read_by_its_corners_side` (25989): doc "or its sign is not read (the reflex one)". Green under `stripend:abs`.
- Other rows do go red: `cap:zero`/`cap:abs` on `a_presented_end_holds_the_faces_part_at_random` (seeded), `lines_not_of_one_convex_piece_are_local_and_a_rim_facing_a_hole_is_a_strip`, (`abs` also) `a_cell_past_a_far_edge_facing_away_is_not_vacuous`; `stripend:abs` on the first two.

**MINOR 4 — the surviving `monotone` midpoint mutant is told from the head by a fixture; the PR's reason is wrong for this site (test gap + claim; DEMONSTRATED).** Unit sphere, `monotone(s, u, v)`: `(0,1)×(0,1)` and `(0,0.3)×(1.2,1.5)` → head `false`, `monotone:mid` `true`. The enclosure is over a whole rectangle, so midpoint and enclosure differ at any cell not yet small, not "only at a fold". Those cells are one-to-one in fact; I found no cell that is not one-to-one that the mutant certifies (tried u-spans 2π, 2π+0.2, 6.5, 7, and five across the pole) and no body. `monotone:abs` is also green: no row has a least eigenvalue decided negative.

**MINOR 5 — filings say more than was measured (doc/claim; DEMONSTRATED for the first). Claim 11 partly falsified.**
- `work/embed/a-two-line-corner-is-decided-acute-…md`: "the band here moves cells between two sound readings rather than refusing". Measured on head (`sector_of_reach`, cell holding the vertex): a `1e-9`-rad spike is `Structural` at reach `1e-2` and `1`, `Pair` at reach `100`. Not decided acute, the ray is the normals' sum and its lean is `1−cos θ`, which holds zero below about `1.5e-8` rad. So `in_quadrant`'s band decides refuse-or-cut for thin spikes.
- Both new issues are `cost: E`; each owes re-stated rows and a five-population measurement, the work this unit priced `M`.
- `work/embedcorner/a-strips-middle-…md`: "measured that no buildable body puts a face narrower than the band on these leans' path"; the unit built five candidates.
- Unit row: "That row's note of 2026-11-24"; the note is headed 2026-11-23.
- The germ seed line: not re-run.

**NOTE a — contract question for you (not a finding against the ruling).** The cap over the base and the strip end's far ends are positions of two edges of one face that do not meet, not rates at a contact. Read as signs, an end `1e-17` wide at `x=10` is presented (`END w 1e-17: Ok(true)`). `[topology.tiers]` lists a distance "past the band where it stands a piece clear of a separator"; the PR treats these as signs and rests on the refusals below. All my bodies bore that out.

**NOTE b — what refuses in-band faces is often the pair budget, not a builder, tier 3 or `Crosses`.** Head and main alike: tongue and dip at `3ε` and `Kε/2` → `Refused(Budget{Pairs 65536})`; slot at `3ε`, `Kε/2` and dip at `0.5ε` → `Crosses`; spike/slit at `0.5ε` → `LaminaWedge`; others builder panic. `narrow_faces_rows` pins `0.5ε` only, axis-aligned.

**NOTE c — rotation dependence on main and head (not this unit's).** Sliver `1e-2 × 2Kε` and spike `w=2Kε`: `Embedded` axis-aligned, `Refused(Budget)` turned 0.3 rad or mirrored-turned. Slit `w=2Kε`: `Refused(Budget)` in all poses.

**NOTE d — two sweep rows red on main and head with the same messages:** `a_cone_apex_meets_a_vertex::an_hourglass_touches_at_the_apex_alone` (`ClassUnheld … NoBound(Cone)`) and `…::the_body_two_tipped_cones_share_is_refused_within_a_few_splits` ("refused at Departure: Embedded", a must-refuse body reading Embedded). The PR does not name its six sweep reds.

**NOTE e — a body does tell `leaves_line`'s midpoint and zero-held mutants:** on the fillet corner above, `leavesline:mid` and `leavesline:zero` turn `2v1×12v1` (the straight-angle pair the head refuses) `Embedded`.

## Claims

1. **Held, by inspection.** `leaving`: `(d_b τ_a − d_a τ_b)·side` with `τ` enclosed over `ts=[ta,tb]` (`graph_read` 14427) is `h′·|τ_a|` wherever the edge is over the columns. `leaves_curve`, `leaves_line`: rate over each piece's own parameters, pieces consecutive from the vertex. `advance`/`column_advance`/`line_advances`: rate or step over the piece. `monotone`: `rect_jet` over the whole rectangle, interval `λ_min` of the symmetric part; the mean Jacobian's entries lie in the same enclosures, so one-to-one follows. Leans and `pvc`: side of a line, direction is `toward_face`'s. No site where the sign holds and the fact fails.
2. **Held, by inspection.** `on_vertex` is asked before the sign on the same path in `leaving` (11617), `leaves_curve` (11763) and `leaves_line` (13644), and its argument needs only a strictly growing height. The advance and `monotone` are exact facts of one curve or surface. The leans have no concession; see claim 3. I found no site where the lever alone stood before a wrong certificate.
3. **Held.** 34 profiles × 3 poses × 2 scalars (204 asks) on head and main: verdicts identical, 11 receipts differ. No in-band body `Embedded`. 9 crossing or pinched dips × 3 poses × 2 scalars on head: all `Crosses`.
4. **Partly falsified** (MINOR 1). Sweep: 26 rows of four embedding modules on head, 24 ok, 2 red (NOTE d). Receipts not compared: the PR names none of the 26 rows. Tour not run.
5. **Mostly held.** Each re-stated row keeps a refusing half, but two are decorative (MINOR 3). The `1e-17` spike reading `Structural` is a property of the normals'-sum ray on a corner `in_quadrant` does not decide acute; it holds equally at `1e-9` rad and moves with ε through `in_quadrant`'s band. It is not a property of the enclosure at every ε.
6. **Held.** 15 added or re-stated rows green at ε 1e-9, 1e-6, 1e-12 (also 1e-15). No silent skip in the added rows. The three acute rows print `SKIPPED` for θ=1e-6 at ε=1e-6 and reach their in-band legs only there.
7. **Table reproduced**, 35 mutants over 675 rows (the PR's filter gives 675 now, not 534). Green cells are the PR's: `monotone:mid`; `pvc:mid/zero/lever`; `stripend:mid/zero`; `ray:mid`. Lever reds match the PR's named rows. Survivors: `monotone:mid` told by a fixture (MINOR 4). Not told: strip end at widths 0, ±5e-324, ±1e-300, ±1e-17, ±1e-12; `ray:mid` over 96 spike legs (3 reaches × 8 angles × 2 signs × 2 cells); `pvc` not attempted. `column` lever not built.
8. **Held.** I read all 76 decision sites in `injective.rs`'s non-test code; no levered site of the shape beyond the PR's list. Not swept: `clearance.rs` and helpers outside the file.
9. **Held.** Census green at 364 on a clean checkout of the head. The diff removes two lines holding four endpoint reads (`leaving`'s scale, `advance`) and adds none in non-test code.
10. **Falsified** (MINOR 2).
11. **Partly falsified** (MINOR 5).

## Style

Exercised: Q1 (prose and data sweep of decision sites), Q2, Q3 (by mutant), Q4 (grep of site names across repo), Q5, Q6, Q7. Q8: read every changed function, `narrow_faces_rows.rs` and every added or re-stated row in full; did **not** read `injective.rs` (57.5k lines) end to end, nor `clearance.rs`.

- `injective.rs:1521` beside `1571-1576`, `2149`, `12479-12483`, `13789-13793`, `17517-17520`, `18142-18146`, `19209-19213`. The new `enclosure_sign_as` is the eighth spelling of `decide(row, Margin::sign_of(x), Band::enclosure_sign())`; the seven older ones are still written by hand. The unit made one helper for its nine sites and left the copies it sits beside. I would look in `clearance.rs` and `validate` for more. **sure**
- `injective.rs:7306-7315`, `7392`, `7601-7604`. Under the one name `SELF_INTERSECTION_CORNER`, `present_plane` now reads some leans by sign and others in metres at the band, through two closures (`leans_in`, `positive`). One predicate name carries two dimensions, which the dimension ledger's one row cannot state. **likely**
- `injective.rs:7717-7721`, `7734`. The comment says the ray test reads "the sine's sign"; on the normals'-sum path the enclosed quantity is `1−cos θ`, undecided to about `1e-8` rad. The row at 24820 pins `1e-17` and calls it a rounding, where `1e-9` reads the same. **sure**
- `injective.rs:25989`, `26017`. Row docs name a red condition a built mutant does not produce (MINOR 3). **sure**
- `injective.rs:48559`. "Red if … its sign is not read": green with the sign's direction ignored (`monotone:abs`). **sure**
- The six "however small" rows each test one magnitude (`1e-12`, `1e-15`). The PR body says a subnormal is left undecided; no row is at that edge. My strip end at `1e-300` read `Local`, at `1e-17` presented; I could not tell what refuses in between. **unsure**
- `injective.rs:15182` "as before"; `1513-1516` and `15175-15181` argue against multiplying by a lever. Present-tense docs carrying the removed design's rebuttal. **likely**
- `injective.rs:7721`, `10260`. Two comment lines left unwrapped by the edit; 12 such lines in the file. **sure**
- `narrow_faces_rows.rs:1-7`. "No body built here puts the narrow face on the leans' own path" is asserted by nothing; the two bodies are axis-aligned at `0.5ε`. The three builder refusals the clause also relies on have no row. A measurement with no guard and no reason at the claim site. **likely**
- `injective.rs:24335-24342`, `24485-24491`, `24519-24525`. `Local | Structural` accepts a terminal refusal becoming a split to depth; at θ=1e-7 that is what moved. Nothing pins which. **likely**
- `injective.rs:11605-11633`. `leaving` no longer returns `None` on a degenerate scale; it returns `Leaves::Undecided` and `graph_read` goes on to `line_onward`, which can type `Structural` where main returned nothing. I could not build a case. **unsure**
- `injective.rs:12665-12668`, `11965-11968`, `14059-14061`. A strictly negative enclosure of any size now types `Structural` ("no smaller cell changes it") where main split until depth. Same verdict in everything I ran. **unsure**
- PR body. Row counts (534), the fillet story and "no body does" predate the merges; the body is the decision record. **sure**

## Spec deviations

Reported by the author: `in_quadrant` and the strip middle left levered and filed; eight rows re-stated; three acute rows weakened to `Local | Structural`. Not reported: the dimension ledger and four in-file docs left at the lever; the `2v1×9v1` claim stale on the base; `column`'s lever mutant is described but the "534-row" set is now 675.

## Rubric

- Idiom and structure: 4. One helper, used alike at nine sites, lever arguments removed cleanly; seven older spellings left beside it.
- Test quality: 3. Lever mutants each go red on a named row; two must-refuse legs and one "sign" claim are not pinned, one survivor is distinguishable.
- Doc and comment honesty: 2. Four in-file docs, four ledger rows, one filing sentence and the PR's headline example are untrue on this head or base.

## Executed vs read

Executed (unoptimised test profile; binaries copied out per tree after the shared target dir let main's build replace the head's once):
- 35 mutants (`flip`, `mid`, `zero`, `lever`) + 9 `abs`, each `WAS_MUTANT=<site>:<kind>` over `injective:: clearance:: narrow_faces_rows::`;
- `review_was_probe_narrow_faces` on head and main; `review_was_probe_crossing` on head;
- `review_was_monotone_cells`, `review_was_spike_angles`, `review_was_end_widths` on head and under mutants;
- `review_was_fillet_probe` on head, main, and eight lever/mid/zero mutants;
- 15 rows at five ε; the endpoint census on a clean head worktree; four sweep modules on head, two rows on main.

Read only: the sweep and tour populations, receipts, the germ fuzz seed, hosted run contents. Wall clock: about 55 minutes by the container's clock.
