# PR 9607: blind coding of reviews A and B

Coder read only `A.md` and `B.md`. The Style sections are not coded as findings. Where a Style item is the same defect as the other review's finding, it is cited as evidence for BILATERAL. Items in a review's "Spec deviations" section that are not Style are coded where they state a defect the numbered findings do not already state: B-SD1 to B-SD4 here. A's spec-deviation items all restate numbered findings.

Severity labels: M = MAJOR, m = MINOR, N = NOTE, SD = a SILENT spec-deviation item (no severity given).

## 1. Every finding, coded

| id | label and subject | class | evidence | code | pairs with | notes |
|---|---|---|---|---|---|---|
| A-M1 | MAJOR 1: the hosted rustdoc gate is red on four intra-doc links this diff broke (cells.rs 365/370, implicit_chart.rs 342, certify.rs 2788); also the certify.rs sentence is stale (Q4) | doc-only (broken doc links), which makes a CI gate fail; see Caveat 3 | executed: red CI row (hosted run 50485881405, lint job, step 17) | BILATERAL | B-M1, B-SD4 | both MAJOR. A adds that the certify.rs sentence's reference must be re-pointed (A-S9). |
| A-m1 | MINOR 1: the keep's boundary at ε and the arm's turn at Kε are not pinned | test-gap | executed: surviving mutants `r-keep-1.5` and `r-arm-1.9`; killing rows written and run | BILATERAL | B-M2 (`keep-2eps`, `certain-past-5eps`), B-N5 | **severity: A MINOR, B MAJOR.** One finding in A covers two defects (D2, D3). |
| A-m2 | MINOR 2: no row reaches either arm of the slab bisection's failed settle (`push_boundary`); the new `StepRefinementFailed` refusal is unmeasured | test-gap | executed: `r-slab-undecided-outside` and `r-slab-certain-refuses` survive 8,491 ci rows plus 3,691 geom-brep rows | BILATERAL | B-M2 (`slab-any-outside`) | **severity: A MINOR, B MAJOR.** A also planted the opposite mutant (certain arm refuses), which B did not. A also names the new refusal class, which B does not. Both trace to one untested match. |
| A-m3 | MINOR 3: at PR 9580's least admitted ε, the committed fixtures cannot observe the plane × wall re-posing. Three of the five killing rows test a band no admitted run can be at. | test-gap | executed: `review_probe_*` rows at 1.4e-12 and 2e-12, with and without `world-coordinates` | BILATERAL (partial) | B-m4 (deviation 9: the seven rows' ε sit below 9580's floor) | both MINOR. B notes the fact (the rows' ε are below the floor) only as an unscheduled deviation. A measures the consequence. See Caveat 4. |
| A-m4 | MINOR 4: the PR body and deviation 5 misdescribe the R3 quadric lane, which is wholly world-read | claim-only | by inspection (`system.rs:129–150`) | BILATERAL | B Spec-deviations remark on deviation 5; B rubric | **severity: A MINOR, B an unranked spec-deviation remark.** |
| A-m5 | MINOR 5: the settle loop has a second copy (`pair.rs` `settle_crossing`) and a third (`section.rs` `settle_by`); no mutant reaches the copy | code (duplication) and test-gap | by inspection; that the copy is unpinned is inferred from the mutant's scope, and no mutant was planted in the copy | BILATERAL | B-SD2, B-S1; A-S1 | **severity: A MINOR, B SILENT deviation / Style.** B raises the duplication and the clash in meanings of `Stall` and `Cap`, not that the copy is unpinned. |
| A-N1 | NOTE 1: leaving the anchor's reach is spelled four ways, two of them undisclosed | contract-API | by inspection | BILATERAL | B-m5, B-S5; A-S4 | **severity: A NOTE, B MINOR.** B adds that `CARRIER_OFF_GRID` and `OffAnchor` have no end-to-end row. A's C5 also says they look unreachable. |
| A-N2 | NOTE 2: the node width is read after the snap widens the box (an undisclosed cost) | code | by inspection | UNILATERAL A | none | B-S5 names the node frame's `on_grid` only as one of the four spellings, not this cost. |
| A-N3 | NOTE 3: `RefusedArm::Straddle` stands in for "undecided, no value read" at three sites; deviation 1's wording does not match | contract-API | by inspection | UNILATERAL A | none | B-N4 touches `MarchShortOfFit`, but on its `off_domain` clause, a different defect. |
| A-N4 | NOTE 4: the tallies' meter cannot see the keep or the stops (they are f64 branches, not counted decisions) | claim-only (evidence for C1) | by inspection; the meter was not run | BILATERAL (partial) | B-m3 | **severity: A NOTE, B MINOR.** Same subject (the C1 meter is blind), different blind spots: A says decisions only, B says the slow set and the ε values. See Caveat 4. |
| A-N5 | NOTE 5: `SeedRefinementFailed` is read as "no branch here" whatever its arm; a sixth stopped-short approximation | contract-API | by inspection | BILATERAL | B-N8, B-S15 | both NOTE. |
| A-N6 | NOTE 6: the write-back rule's content is pinned only by its panic; the far rows assert loosely | test-gap | executed: `r-snap-skip`, `r-carrier-snap-skip`, `r-writeback-no-assert` | BILATERAL | B-m6, B-S11; A-S7 | **severity: A NOTE, B MINOR.** |
| A-N7 | NOTE 7: a partner left out of the anchor's set is unpinned | test-gap | executed: `r-anchor-no-partner` survives | BILATERAL | B-M2 (`anchor-no-partner`), B-S8 | **severity: A NOTE, B MAJOR.** B argues a soundness consequence (`Anchor::about` has no exactness check, so a door could certify a pair half an ulp from the stored one). A explains the survival by fixture geometry. |
| A-N8 | NOTE 8: the unit row still reads `parked`, `blocked_on: [9022]` | doc-only (tracker) | by inspection | BILATERAL | B-N9 | both NOTE. |
| A-N9 | NOTE 9: two random-seed fuzz rows failed locally, in code this diff does not touch | off-target / claim-only | executed (failed locally once) | BILATERAL (partial) | B-N10 | both NOTE. Common row: `pcurve_cache … a_cone_sections_form_stays_within_its_bound`. A's second row (`curve_pair … oracle`) is A's alone. |
| B-M1 | MAJOR 1: the hosted gate is red on this PR's own doc links | doc-only, which makes a CI gate fail | executed: red CI row (same job and step) | BILATERAL | A-M1 | both MAJOR. |
| B-M2 | MAJOR 2: four mutants on soundness paths survive every geom-brep row (`keep-2eps`, `certain-past-5eps`, `slab-any-outside`, `anchor-no-partner`) | test-gap | executed: each survives 3,142 fast rows at three ε and six new slow rows; the first three also survive 552 slow rows | BILATERAL | A-m1 (D2, D3), A-m2 (D4), A-N7 (D5) | **severity: B MAJOR; A MINOR, MINOR, NOTE.** One finding covering four defects. Each of the four is matched by an A mutant on the same site. |
| B-M3 | MAJOR 3: a row this PR rewrote (`a_wall_too_large_for_its_coordinates_refuses_at_its_accounting`) is red at ε 1e-12. The PR moved it to the slow set, which the nightly runs at every ε, so main goes red. | test code (a wrong assertion that turns CI red); see Caveat 1 | executed: red probe at 1e-12 on head, green on base, repeated twice | UNILATERAL B | none | A ran the slow set at the default ε only, and listed "the slow set at 1e-12 and 1e-6" among what the gate did not run. A never mentions this row or this failure. |
| B-m1 | MINOR 1: the two-round stall ends a Newton that has not begun to converge and reads it sign-certain; starts that base settled now refuse | code | executed: `rv_stall_against_eight_corrections`, 168,000 starts | UNILATERAL B | B-SD1, B-N6 | MINOR, so not in the tally. |
| B-m2 | MINOR 2: the body's class 1 is wider than stated; a sphere of 800 m and a cylinder of 600 m at 1.37e-12 turn an instant refusal into a slow one | claim-only | executed: `rv_far_pose_battery` on base and head | UNILATERAL B | none | Not the same as A-m3 (other fixtures, other effect). |
| B-m3 | MINOR 3: the meter behind C1 cannot see the slow set, demos, Python, or 1.37e-12 | claim-only | by inspection (B covered part of the gap by running the slow set) | BILATERAL (partial) | A-N4 | see A-N4. |
| B-m4 | MINOR 4: five disclosed deviations (5 to 9) are narrowings with no scheduled follow-up | doc-only (process) | by inspection | BILATERAL | A-S10 (Style: deviations 5 to 8 unscheduled); A-m3 (deviation 9) | **severity: B MINOR, A Style only.** |
| B-m5 | MINOR 5: `CARRIER_OFF_GRID` and `OffAnchor` have no end-to-end row; the anchor's snap has four different endings | contract-API and test-gap | by inspection (144 battery rows met neither) | BILATERAL | A-N1 | see A-N1. |
| B-m6 | MINOR 6: the seven-row assertions do not pin the write-back | test-gap | executed: `writeback-lenient` and `box-nearest` killed only by unit rows | BILATERAL | A-N6 | see A-N6. |
| B-N1 | NOTE 1: `Anchor::of` on an empty point set | code | by inspection (no such caller found) | UNILATERAL B | none | |
| B-N2 | NOTE 2: `about` rounds on points the anchor was not chosen over (centre, seeds); benign | code | by inspection | BILATERAL | A per-claim C4 ("domain centre and seed are re-posed inexactly, by design") | A states it as a fact under C4, not as a finding. |
| B-N3 | NOTE 3: the tangent fixture answers differently by door at a far pose | code (off-target) | executed: `rv_touch_gap`, battery | UNILATERAL B | none | |
| B-N4 | NOTE 4: `MarchShortOfFit`'s `off_domain` clause is unpinned | test-gap | executed: `short-ignores-offdomain` survives | UNILATERAL B | none | |
| B-N5 | NOTE 5: `keep-strict` (`<` for `≤`) survives | test-gap | executed: surviving mutant | BILATERAL (via D2) | A-m1 | Traces to the keep's boundary at ε. |
| B-N6 | NOTE 6: reading a sign-certain stall as "outside" in the slab bisection is ratified; B-m1 measures what it can misread | claim-only (commentary) | by inspection | UNILATERAL B | B-m1 | Commentary on D21. |
| B-N7 | NOTE 7: the deleted `SSI_SETTLE_MAX` doc recorded that 0.9ε escalated limb 2; head keeps up to ε | code | executed: could not make it bite | UNILATERAL B | none | |
| B-N8 | NOTE 8: `SeedRefinementFailed` ends as a lever whatever its arm | contract-API | by inspection | BILATERAL | A-N5 | |
| B-N9 | NOTE 9: the unit row still reads `parked` | doc-only (tracker) | by inspection | BILATERAL | A-N8 | |
| B-N10 | NOTE 10: a `pcurve_cache` fuzz row went red once at 1e-12, then green | off-target | executed | BILATERAL (partial) | A-N9 | |
| B-N11 | NOTE 11: three `pair_section` node rows take about an hour at 1e-12, on base as on head | off-target | executed (timing) | UNILATERAL B | none | A stopped three different, planar topo rows at about 466 s. |
| B-SD1 | SILENT 1: the two-round stall refuses starts the base settled | code | executed | UNILATERAL B | B-m1 | Duplicates B-m1 (D21). |
| B-SD2 | SILENT 2: a second and third copy of the stop rule | code (duplication) | by inspection | BILATERAL | A-m5 | |
| B-SD3 | SILENT 3: `mutant()` and `MUTANT_SITES` are `pub` in the shipped crate, read on production paths | contract-API | by inspection | BILATERAL (via Style) | A-S14 (Style); B-S3 | **severity: B SILENT deviation, A Style.** |
| B-SD4 | SILENT 4: the rustdoc pass was not run | claim-only | executed (hosted log) | BILATERAL | A-M1 | Duplicates B-M1 (D1). |

## 2. Dedup

- **D1**, the rustdoc gate is red on four broken links: A-M1, B-M1, B-SD4 (A-S9 on the stale sentence).
- **D2**, the keep's boundary at ε is unpinned: A-m1 (`r-keep-1.5`), B-M2 (`keep-2eps`), B-N5 (`keep-strict`); A-S8.
- **D3**, the arm's turn at Kε is unpinned: A-m1 (`r-arm-1.9`), B-M2 (`certain-past-5eps`).
- **D4**, the arms of the slab bisection's failed settle are unpinned: A-m2, B-M2 (`slab-any-outside`).
- **D5**, the anchor's inclusion of the partner is unpinned: A-N7, B-M2 (`anchor-no-partner`); B-S8.
- **D6**, the write-back's exactness is pinned only by unit rows and its panic: A-N6, B-m6; A-S7, B-S11.
- **D7**, the off-anchor condition has four spellings and endings: A-N1, B-m5; A-S4, B-S5.
- **D8**, the R3 lane is misdescribed in the body and deviation 5: A-m4, B's spec-deviation remark.
- **D9**, three copies of the settle and stop rule: A-m5, B-SD2; A-S1, B-S1.
- **D10**, `SeedRefinementFailed`'s ending ignores its arm: A-N5, B-N8; B-S15.
- **D11**, the unit row's status is stale: A-N8, B-N9.
- **D12**, the off-target `pcurve_cache` fuzz row: A-N9, B-N10.
- **D13**, the C1 meter is blind: A-N4, B-m3 (partial).
- **D14**, the seven rows' ε sits below 9580's floor: A-m3, B-m4 (partial).
- **D15**, the disclosed deviations are unscheduled: B-m4; A-S10.
- **D16**, mutant hooks are compiled into production: B-SD3; A-S14, B-S3.
- **D17**, the inexact re-posing of the centre and seeds: B-N2; A's C4.
- **D18**, the node width is read after the snap: A-N2.
- **D19**, `Straddle` stands in for "undecided": A-N3.
- **D20**, the rewritten row is red at 1e-12: B-M3.
- **D21**, the two-round stall refuses where base settled: B-m1, B-SD1, B-N6.
- **D22**, class 1 is wider than the body says: B-m2.
- **D23**, `Anchor::of` on an empty set: B-N1.
- **D24**, the tangent fixture answers differently by door: B-N3.
- **D25**, `MarchShortOfFit`'s `off_domain` is unpinned: B-N4.
- **D26**, the `SSI_SETTLE_MAX` 0.9ε note: B-N7.
- **D27**, the slow node rows at 1e-12: B-N11.

BILATERAL after dedup: 17 (D1 to D17). UNILATERAL A: 2 (D18, D19). UNILATERAL B: 8 (D20 to D27).

## 3. Tally

UNILATERAL MAJOR findings: **B-M3 only.** A has no MAJOR that is unilateral: its one MAJOR is D1, which is bilateral.

B-M3 (D20), the rewritten row is red at ε 1e-12:
- (a) UNILATERAL and raised as MAJOR: yes. A never mentions the row or a red at 1e-12.
- (b) Defect class: test code. The row's assertion is false at 1e-12, and that turns CI (the nightly) red. That is a code or test defect, not a doc or claim. Passes (see Caveat 1).
- (c) Dedup: one underlying defect, counted once.
- (d) Demonstrated by execution: yes. A red probe (`CAD_TOLERANCE_EPS=1e-12` nextest run: FAIL on head, PASS on base), repeated twice.
- (e) Fair pair: yes (section 5).

**Enters the tally.**

Tally: **A 0, B 1, total 1.**

The unilateral findings that are not MAJOR are recorded and excluded by (a): A-N2, A-N3, B-m1, B-m2, B-N1, B-N3, B-N4, B-N6, B-N7, B-N11, B-SD1.

## 4. Severity divergences and contradictions on facts

Severity divergences (bilateral defects only):
- D2 and D3, the keep at ε and the arm at Kε: A MINOR, B MAJOR.
- D4, the slab bisection arms: A MINOR, B MAJOR.
- D5, the anchor's partner: A NOTE, B MAJOR.
- D6, the write-back pinning: A NOTE, B MINOR.
- D7, the off-anchor spellings: A NOTE, B MINOR.
- D8, the R3 lane misdescribed: A MINOR, B an unranked spec-deviation remark.
- D9, the settle copies: A MINOR, B a SILENT deviation and Style.
- D13, the meter blind: A NOTE, B MINOR (partial overlap).
- D15, the unscheduled deviations: A Style only, B MINOR.
- D16, the production mutant hooks: A Style only, B a SILENT deviation.
- D17, the inexact centre and seeds: A a per-claim remark, B NOTE.

Same severity: D1 (both MAJOR), D10, D11, D12 (both NOTE), D14 (both MINOR).

Contradictions on facts: **none.** Two tensions, neither a contradiction:
- D5, why `anchor-no-partner` survives. A says every fixture's partner origin lies inside the wall's range on each re-posed axis. B says `Anchor::about` has no exactness check, and that a 700 m plane-origin fixture in B's own battery would kill a row that asserted exactness. The two are compatible: no committed fixture exercises the case.
- The snap-removal kills: A's `r-carrier-snap-skip` turns 7 to 8 far rows red; B's `carrier-unsnapped` is killed by four far-pose rows and survives the fast set. The counts differ, but the mutants and row sets may differ too. This is not a contradiction.

## 5. Fair pair

Fair. Neither review says it was interrupted, killed, truncated or lost a session.
- A stopped three planar topo rows at about 466 s by its own choice, giving a reason (the rows do not reach the march). A also chose not to build a base worktree or run the meter, and says so. Both reviews end in full sections, and A has an addendum of final runs.
- B stopped two node rows unfinished by its own choice (NOTE 11, equally slow on base). B found and corrected a method error of its own: a shared target dir. It discarded the spoiled runs and re-ran them. B ran base-against-head comparisons. A did not, which is a difference in method, not an inability to run it.

Neither review fails item 4.

## 6. Caveats

1. **The class of B-M3.** I coded it as test code. A coder could instead call it claim-only: the defect is the row's sentence "at every ε" and the body's "failures match base", and the code under test behaves better. Under that reading B-M3 fails (b), and the tally is **A 0, B 0, total 0**. I kept it as code because the artefact is an executable assertion that turns CI red.
2. **Whether A "mentioned" B-M3.** A lists "the slow set at 1e-12 and 1e-6" among what the hosted gate did not run. A strict coder could count that as A noting the same gap. That would make B-M3 bilateral and the tally **0 / 0 / 0**. I did not, because A names no row and no failure.
3. **The class of D1** (doc-only, or code because it fails a CI gate) does not matter, since D1 is bilateral.
4. **D13 and D14 are partial overlaps** that I coded BILATERAL. A coder could code them UNILATERAL A (A-N4, A-m3) and UNILATERAL B (B-m3). Neither is MAJOR, so the tally does not change. The bilateral count would fall from 17 to 15. Merging D2 with D3 (A states them as one finding) would make it 16, or 14 together with the previous choice.
5. **Splitting B-M2 into its four mutants** does not change anything. Each of the four matches an A mutant on the same site (`r-keep-1.5`, `r-arm-1.9`, `r-slab-undecided-outside`, `r-anchor-no-partner`), so all four stay bilateral. That B-M2's components are MAJOR while A ranks them MINOR or NOTE is a severity divergence, not a unilateral finding.
