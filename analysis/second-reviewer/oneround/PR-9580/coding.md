# Blind coding of reviews A and B, PR 9580

Coder read only `A.md` and `B.md`. The Style sections were not coded as
findings. Where a style item in one review is the same defect as a finding
in the other, it is cited as evidence for BILATERAL.

Finding ids: A-M1..M5 are A's MAJOR 1–5, A-m6..m11 are A's MINOR 6–11, and
A-N12..N15 are A's NOTE 12–15. B-M1..M4, B-m1..m8 and B-n1..n6 follow B's
own labels. B-n1 and B-m6 each hold separable points, so they are split
into sub-ids (a, b, c).

## 1. Every finding, coded

| id | label and subject | class | evidence | code | pairs with | notes |
|---|---|---|---|---|---|---|
| A-M1 | MAJOR. The family rows read hand copies, not the sites' formulas; C2 and the README overclaim | test-gap (and claim) | executed: two site mutants (`sphere_gap`, `apex_on_torus`) leave the family rows green. Probe A: the site's `square_part` reads worse (18.92 against 16.55 u·D) | BILATERAL | B-M2 | Same severity. Both reviews give the same reason (geom-core cannot see the sites) and both note the copies are not step for step |
| A-M2 | MAJOR. The reach door admits carriers on which the family criterion reads past the floor | contract-API (the door's criterion against the README's promise), with a test-gap (the rows never draw such carriers) | executed: probe B is red on the instrument (35.47 / 47.30 u·D against 32). Exact check: true error at most 10.1 u·D, so no wrong verdict | BILATERAL | B-M4 | Same severity. Both reviews say the true error is inside the budget. B also lays the fault on the approved sentence |
| A-M3 | MAJOR. The refusal advises loosening ε ("or loosen the tolerance", "admitted from eps = …"), which ratified `[tolerance.recourse]` forbids; no doc was revised | contract-API (a refusal's behaviour against a ratified clause) | by inspection. A labels it BY-INSPECTION. The text shows in executed probe output, but nothing red shows the violation | UNILATERAL A | none | B never raises the recourse clause. B's rubric praises the error's "recourse" and B's E3 is about the admitting ε's value being unpinned, a different defect |
| A-M4 | MAJOR. The count sent to Ev understates N1 at the default ε (the "10 to 200 nm" figure holds at one size) | claim-only (PR body / BODY.md) | executed: natural frusta at r = 10–500 m are refused at the default ε and build with the door off | BILATERAL | B-n1a | Severity divergence: A MAJOR, B NOTE. A's N3 sub-bullet pairs with B-n1b; see Contradictions |
| A-M5 | MAJOR. The rows do not pin the reach door: four soundness mutants and one order mutant survive | test-gap | executed: reach ×1.5 and ×1.4, stored surface asked in place of its image under a motion, four kinds unread, and reach before box at the edge door all survive | BILATERAL | B-M3 | Same severity. Partial overlap. Both have: reach ×1.4, spindle radius, spiric offset arm, ellipse `semi_v`, edge-door order. A only: the motion mutant (asks the stored surface, survives at both ε). B only: O2 (the edge door's reach ask deleted outright), D3, E3, and T3 survives in topo where A's topo order mutant went red (see Contradictions) |
| A-m6 | MINOR. An edge's carrier is not asked where a motion places it, nor at rest at the gate | code | by inspection | BILATERAL | B-n2 | Severity divergence: A MINOR, B NOTE. "Nor at rest at the validate gate" is A only |
| A-m7 | MINOR. The door reads the reach of the band it is handed, not the run's | contract-API | by inspection | BILATERAL | B-m2 | Same severity. Both say it is disclosed in BODY.md, and both cite the d2 rows' band |
| A-m8 | MINOR. What the door admits without asking: non-finite lengths are filtered out on a doc's word, and a non-Negative `Interval` verdict admits | code | by inspection | BILATERAL (partial) | B Style 18 (the non-finite half) | B has only the non-finite half, as style. The wide-`Interval`-enclosure half is A only |
| A-m9 | MINOR. `Surface::Approx` and splines list nothing; the claim that the box bounds a spline's control net is unshown | code | by inspection | BILATERAL (partial) | B-n3 | Severity divergence: A MINOR, B NOTE. The `Approx` half is A only |
| A-m10 | MINOR. The kink row's arm matches a substring, so it cannot tell the edge door's reach refusal from the filed defect | test-gap | executed (the row's text at the least ε was read) | BILATERAL | B Style 8 | B has it only as style ("two substrings … where the typed `PastRoundingReach` is available"). Both reviews hold the least-ε `[]` to be honest |
| A-m11 | MINOR. At the least ε, ordinary frusta stop as a "kernel defect" (unified conventional residual) before any door | code (attribution unknown) | executed (probe at the least ε); main not run | UNILATERAL A | none | Related to, but not the same as, B-n1c: a different body and a different error (`KernelLimit` on arcs) |
| A-N12 | NOTE. BODY.md's "main's reach was 6.9× longer" is wrong; it was 2× | doc-only | by inspection (arithmetic) | BILATERAL | B-m4 | Severity divergence: A NOTE, B MINOR |
| A-N13 | NOTE. Readers of the reach got half of it; the mate value's and the spline foot's readings are not named | doc-only (undisclosed effect; A did not re-measure a verdict) | by inspection | BILATERAL | B-m4 (second half) | Severity divergence: A NOTE, B MINOR. Both name `rigid_motion` and `mate/value`. A lists it as SILENT under spec deviations |
| A-N14 | NOTE. 22 offer rows stand down at the least ε | test-gap | by inspection | BILATERAL | B-m6a | Severity divergence: A NOTE, B MINOR. Counts differ (22 against 21). B adds that several are not offer rows |
| A-N15 | NOTE. `tier_gate`'s `eps_in` rows still read `1e-12` | test-gap | by inspection | UNILATERAL A (see Caveat 1) | none (B-M1 is the same class, a different row) | A says the row passes and calls the ε_in question "not this unit's" |
| B-M1 | MAJOR. Rows keyed to ε = 1e-12 were left behind and are red at the least ε (`ladder_rows`, `near_tangent_census_edge_face_lane`, `shell_general_door`), plus a read-only list of the same class | test-gap / code (test code and nightly regex) | executed: three red rows at `CAD_TOLERANCE_EPS=1.37e-12` (41/43 passed; the same 43 green at 1e-9) | UNILATERAL B | none (A-N15 is the same class, a different row; A's Style Q4 is prose only) | A never mentions any of these rows or any least-ε red |
| B-M2 | MAJOR. The family rows read a copy of each site's formula | test-gap (and claim) | executed: a site mutant in `sphere_gap` leaves the row green | BILATERAL | A-M1 | |
| B-M3 | MAJOR. The reach door is mostly unpinned: 11 of 23 mutants survive | test-gap | executed: mutant table (O1, O2, D2, D3, E3, S1–S4, T3 survive) | BILATERAL | A-M5 | See the A-M5 notes for the partial overlap |
| B-M4 | MAJOR. A reading between admitted carriers carries a length of 2–3 reaches, and the instrument reads it past the floor | contract-API, with a test-gap | executed: five families at 33–38 u·D against 32. `truth.py`: true error at most 9.22 u·D | BILATERAL | A-M2 | |
| B-m1 | MINOR. The composed-frames read-back, printed but not held, passes 32 (33.11 at effort 200); the frames' own term is 91–99 u·D and missing from BODY.md | test-gap | executed (effort 200 and effort 1) | BILATERAL | A Style Q3 (composed-frames row holds 3 of 6; 28.97 against 32; frames' term 91) | Severity divergence: B MINOR, A style only. A's reading stays under 32 at its effort; not a contradiction (B reads 28–30 at effort 1) |
| B-m2 | MINOR. The door reads its reach from whatever band it is handed | contract-API | by inspection | BILATERAL | A-m7 | |
| B-m3 | MINOR. Two doc comments say the reach is asked before the box; the code asks it after | doc-only | by inspection | UNILATERAL B | none | A's C3 notes the order in code but not the comments |
| B-m4 | MINOR. BODY.md's 6.9× is wrong (it was 2×); the pre-existing readers now refuse at half main's lever | doc-only | by inspection (arithmetic) | BILATERAL | A-N12, A-N13 | Severity divergence: B MINOR, A NOTE |
| B-m5 | MINOR. BODY.md contradicts the tree on the kink row (§4 "stays red"; N1 "both kinks pinned") | doc-only | executed (the row is green at 1e-9) plus a read | UNILATERAL B | none | A observes the row green but does not flag BODY.md. Both agree the least-ε `[]` is honest |
| B-m6a | MINOR (part). `the_offer_stands_down` is used on 21 rows, several of them not offer rows | test-gap | by inspection | BILATERAL | A-N14 | Severity divergence: B MINOR, A NOTE |
| B-m6b | MINOR (part). Other rows stand down or loosen at the least ε with no line in BODY.md (`tilted_sphere_pair`, `chords.rs`, the `validate`/`share_nothing` arms, `analytic_image_rows` levers, `asm4_split_inline` ×2.0, …) | test-gap | by inspection | UNILATERAL B | none | |
| B-m7 | MINOR. `arc_held_rows`' "61 least poses refusing" are exact duplicates | claim-only (BODY.md's sentence; nothing is loosened) | by inspection (the table parsed by script) | UNILATERAL B | none | A's Style Q1 on `arc_held_rows` (`band_row`) is a different point |
| B-m8 | MINOR. The README's list of stored lengths is narrower than the code's | doc-only | by inspection | BILATERAL | A Style Q5 ("every length its carrier stores") | Severity divergence: B MINOR, A style only |
| B-n1a | NOTE. N1 scales with the wall; the "10 to 200 nm" figure is the half-metre wall | claim-only | executed: frusta at r = L = 10/100/500 m are refused at the default ε | BILATERAL | A-M4 | Severity divergence: B NOTE, A MAJOR |
| B-n1b | NOTE. N3 at the default ε includes an arc of the Earth's radius; put it before Ev | claim-only | executed on the head only | BILATERAL | A-M4 (N3 sub-bullet) | Contradiction on whether it is newly refused (see §4) |
| B-n1c | NOTE (part). An arc at half the reach refuses with `AnalyticRung3(KernelLimit …)`, unclassed and possibly new outside N1–N3 | code (attribution unknown) | executed on the head; main not built | UNILATERAL B | none | Related to A-m11 in kind (a refusal of unknown attribution), but a different body and error |
| B-n2 | NOTE. A moved body's edge carriers are not asked | code | by inspection | BILATERAL | A-m6 | Severity divergence: B NOTE, A MINOR |
| B-n3 | NOTE. "A spline lists nothing because the box bounds its control net" is unshown | code | by inspection | BILATERAL | A-m9 | Severity divergence: B NOTE, A MINOR |
| B-n4 | NOTE. Families with no row: the eleventh site (`Window::along_b`) is unfiled; with longer lengths in the box the room shrinks to 3.6 u·D | test-gap | executed (the 1.7 km modes: 28.38 u·D); the absence by read | UNILATERAL B | none | A lists only the ray×torus filing, as reported |
| B-n5 | NOTE. `rigid_motion.rs`'s "16u·D, half the floor" holds only for a motion about the box's centre | doc-only | by inspection | UNILATERAL B | none | A cites the frames' term of 91 u·D in style, but does not flag this sentence |
| B-n6 | NOTE. The revolve's internal decisions run before the door; as designed | doc-only (an observation, no defect claimed) | by inspection | UNILATERAL B | none | |

## 2. Dedup

- **D1. The family rows are hand copies, not the sites' formulas**: A-M1, B-M2 (and both reviews' Style Q1).
- **D2. The admitted domain exceeds what the family rows test**, because the door asks each length alone from the centre: A-M2, B-M4.
- **D3. The refusal advises loosening ε, against `[tolerance.recourse]`**: A-M3.
- **D4. The PR body / BODY.md understate what newly refuses**: A-M4, B-n1a, B-n1b (with the N3 sub-bullet).
- **D5. The reach door's tests leave it unpinned** (mutants survive): A-M5, B-M3. Sub-defects inside D5, not split for the tally (see Caveat 3):
  - reach boundary within ×2 (both);
  - kinds unread: spindle, torus minor, spiric, `semi_v` (both);
  - edge-door order (both);
  - topo order (B survives, A red);
  - motion image (A only, but B's T2 is red only at the least ε);
  - edge door deleted, O2 (B only);
  - D3 and E3 (B only; A notes in C3 that `eps_admitting_length` is read only by text).
- **D6. Edge carriers are not asked after a motion** (A: nor at the gate): A-m6, B-n2.
- **D7. The door's reach is keyed to the band handed it**: A-m7, B-m2.
- **D8. The door admits without asking (non-finite; a wide `Interval`)**: A-m8, B Style 18 (the non-finite half).
- **D9. Splines (and A: `Approx`) list no stored lengths**: A-m9, B-n3.
- **D10. The kink row recognises its refusal by substring**: A-m10, B Style 8.
- **D11. Least-ε frusta stop as a "kernel defect"**: A-m11.
- **D12. BODY.md's 6.9× (it was 2×) and the halved reach readers left unreported**: A-N12, A-N13, B-m4.
- **D13. Offer rows stand down at the least ε**: A-N14, B-m6a.
- **D14. A 1e-12 pin left in `tier_gate`, passing**: A-N15.
- **D15. 1e-12-keyed rows left behind and red at the least ε** (one class, three demonstrated rows plus a read-only list): B-M1.
- **D16. Composed-frames read-back unheld, passing 32**: B-m1, A Style Q3.
- **D17. The doc comments on door order are backwards**: B-m3.
- **D18. BODY.md contradicts the tree on the kink row**: B-m5.
- **D19. Other undisclosed least-ε stand-downs and loosenings**: B-m6b.
- **D20. `arc_held_rows` duplicates described as refusing poses**: B-m7.
- **D21. The README's stored-length list is narrower than the code's**: B-m8, A Style Q5.
- **D22. Unclassed `KernelLimit` refusal on half-reach arcs**: B-n1c.
- **D23. Eleventh site with no row and no filing; shrinking room**: B-n4.
- **D24. `rigid_motion` doc true only about the box centre**: B-n5.
- **D25. Internal decisions precede the door (as designed)**: B-n6.

Bilateral underlying defects after dedup: D1, D2, D4, D5, D6, D7, D8, D9, D10, D12, D13, D16, D21. That is **13**. Of these, D8, D10, D16 and D21 are bilateral only through the other review's Style section, so **9** remain if style evidence is not counted.

## 3. Tally

UNILATERAL MAJORs: A-M3 and B-M1.

**A-M3 (the refusal advises loosening ε).**
- (a) Unilateral and MAJOR: yes. B never raises the clause or the advice.
- (b) Defect class: contract-API. It is a refusal's behaviour against a ratified clause. Passes, though it could be read as message text (doc), which would also exclude it.
- (c) Dedup: one defect (D3).
- (d) Demonstrated by execution: **no**. A labels it BY-INSPECTION. The text appears in executed output, but no probe, mutant, pin or CI row is red on the violation, and no wrong value is measured. **Fails.**
- (e) Fair pair: yes (§5).
- Result: recorded, does not count.

**B-M1 (1e-12-keyed rows left behind, red at the least ε).**
- (a) Unilateral and MAJOR: yes under this coding. A never names these rows or any least-ε red. A-N15 is a different row of the same class, which A says passes (see Caveat 1).
- (b) Defect class: test-gap / code. The test rows are broken and the nightly's least-ε legs go red. Passes.
- (c) Dedup: the three red rows and the read-only list are one class, one defect (D15). It counts once.
- (d) Demonstrated by execution: yes. Three red rows at `CAD_TOLERANCE_EPS=1.37e-12`; the same rows are green at 1e-9.
- (e) Fair pair: yes (§5).
- Result: **counts**.

**Tally: A 0, B 1, total 1.**

## 4. Severity divergences and contradictions on facts

### Severity divergences (bilateral findings)

- D4, N1 understated: A MAJOR (A-M4) against B NOTE (B-n1a/b).
- D6, edge carriers after a motion: A MINOR against B NOTE.
- D9, splines / `Approx`: A MINOR against B NOTE.
- D12, the 6.9× claim and the halved readers: A NOTE against B MINOR.
- D13, offer stand-downs: A NOTE against B MINOR.
- D16, composed-frames read-back: B MINOR against A style.
- D21, README stored-length list: B MINOR against A style.
- D10, kink-row substring: A MINOR against B style.
- D8, non-finite skip: A MINOR against B style (partial).
- D1, D2, D5, D7: no divergence (MAJOR/MAJOR, MAJOR/MAJOR, MAJOR/MAJOR, MINOR/MINOR).

### Contradictions on facts

1. **Topo reach-before-box mutant.** A's topo order mutant went red on `review_m4_pr2_transform::an_extreme_scale_image_is_the_session_boxs_to_refuse`. B's T3 survives on a 124-row filter, and B says the box-before-reach order "is held by nothing". The two are reconcilable by scope: B ran a filter, not topo's whole suite, and caveats that survivors may be killed elsewhere. Still, B's "held by nothing" is contradicted for topo by A's execution. Both reviews agree the edge-door (`certify`) order mutant survives.
2. **The Earth-radius arc as newly refused.** A ran the arc with the door off: it refuses on its edge's certificate there too, so A calls it not newly refused. B classes it under N3's new refusals and asks that it go before Ev. B built neither main nor a door-off head, and relies on "by the diff main has no reach refusal". This is a disagreement on newness, settled only by A's door-off run (itself a stand-in for main).
3. **Offer stand-down count.** 22 rows (A) against 21 (B). Minor.

The following differ but are not contradictions:
- The composed-frames read-back: 28.97 (A) against 33.11 (B) at effort 200. B reads 28–30 at effort 1, so the effort differs.
- The family worst cases under the reach draws (for example cone apex–torus 33.11/31.93 in A, 37.84 in B): the draw designs differ.
- The exact-error bounds (10.1 against 9.22 u·D) agree.

## 5. Fair pair

**Fair.** Neither review says it was interrupted, killed or lost. Both deliver every section, a verdict and a full per-claim account.

Recorded points that are not truncation:
- Both read hosted run 50499233117 while it was still in progress. The slow-set job was unfinished and both report nothing for it. This is symmetric and a property of CI, not a cut-short review.
- B: a further least-ε batch of slow rows "was cut off at my 560 s cap with no result recorded". This is the reviewer's own time cap, its own choice, so not truncation; recorded.
- B: "a second reader I set on the run record was stopped before it reported". It reads as B's own helper, stopped, with B doing the reading itself. Recorded; not truncation.
- B's 150 moved test files were read through a delegated read that ran nothing. This is a method choice and is disclosed.
- A: no base worktree; the door-off build stands in for main. A had a `git stash` slip during a mutant build, which A checked did not affect the result. Neither stops a run.
- Neither review built main. This is symmetric.

## 6. Caveats

1. **B-M1 against A-N15 (the class coding).** B frames M1 as a class: "a row keyed to an ε by a literal … left behind". A-N15 (`tier_gate`'s `1e-12` pin) is an instance of that class. If the underlying defect is read as "the 1e-12 sweep is incomplete", B-M1 is BILATERAL (B MAJOR against A NOTE) and fails (a). The tally becomes **A 0, B 0, total 0**. I coded them apart because:
   - A's row is different and passes;
   - A treats it as out of scope;
   - A raises no least-ε red at all.
2. **A-M3's evidence.** If the refusal text printed in A's executed probes counts as a "measured wrong value" (the advice is visibly emitted on a run), A-M3 passes (d). The tally becomes **A 1, B 1, total 2**. If instead A-M3 is classed as message text (doc / claim), it fails (b) and the tally is unchanged.
3. **Splitting D5 (the unpinned door).** I coded A-M5 and B-M3 as one defect, "the door's tests do not pin it". A finer coder could split per mutant:
   - O2 (the edge door's reach ask deletable, survives everything): unilateral B, demonstrated → B +1.
   - D3 (in-band lengths refused): unilateral B → B +1 more.
   - E3: A notes in C3 that `eps_admitting_length` is read only by text, so it is arguably bilateral → +0.
   - A's motion-image mutant (survives at both ε): B's T2 is a different mutant, red only at the least ε, so arguably unilateral A → A +1.

   Under the finest split: **A 1, B 3, total 4**. Under a split of O2 alone: **A 0, B 2, total 2**.
4. **D2's class.** A-M2 and B-M4 are bilateral under any class, so the tally is unaffected. Recorded only because B puts the fault partly in the approved README sentence (contract), while A calls it a test failure on admitted inputs.
5. **Fair pair.** If B's self-imposed 560 s cap on a least-ε batch were read as truncation, the pair would be excluded and the tally would be missing data, not zero. I read it as the reviewer's own choice.
