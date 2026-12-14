# Coding: PR 9147 delta review, head `ad27299cd`, reports A and B

Source read to settle dedup, and only for that: `walk.rs` at `ad27299cd`, lines 238-360 (the walk's arms and `visit`'s error arm) and 1035-1065 (`near_end`).

## Fairness

**FAIR.** Same frozen head, same brief, run concurrently. Neither reviewer was interrupted, truncated or lost in this round. Each chose its own execution: A started the tour and stopped it unfinished; B did not run it.
- B's "uv tour run … lost when this container was replaced" refers to the first round. It explains why B took the body's word on fixes 9 and 15. It does not touch this round's fairness.
- A says the fix brief named two of the other label's rows and a commit. A read nothing of that branch. Immaterial.

## BILATERAL

1. **A shallow crossing at an interior knot escalates.** The knot arm (`walk.rs:316-347`) hands `closed` the two pieces' runs. Shallow, it decides the residual against the band at the runs' ends, where the form has just read past the band. The residual lands in the gap and `closed` returns `Escalated`.
   - A: D2, MINOR, DEMONSTRATED. Red row; 4/18 knot × plane at 1e-9 and 4/20 knot × 1 km cylinder at 1e-12.
   - B: F3, MINOR, DEMONSTRATED (knot refusals whose root lies in the window). The same trigger opens B's F1 (MAJOR).
   - Severity divergence: A MINOR, B MAJOR. B's MAJOR rests on a second defect that A never names: the window. That defect is coded U-B1.
2. **Torus crossings refused by the slope pose, which no row reaches** (`Meter{POSED}`). A: D7, NOTE, DEMONSTRATED (every torus crossing at sine ≤ 1e-4 / 1e-5). B: F3, MINOR, DEMONSTRATED (100×0.1 at 1e-5, 300×0.5 at 1e-6). Both falsify "nothing else moved".
3. **`span_reach` without the surface origin's term goes unpinned** (mutant green). A: D4, MINOR, DEMONSTRATED. B: F6, NOTE, DEMONSTRATED.
4. **The door proving, rather than deciding, a `Band` bracket's ends goes unpinned** (mutant green). A: D4, MINOR, DEMONSTRATED. B: F6, NOTE, DEMONSTRATED; B calls it benign (contradiction 5).
5. **The walk states its own reach.** `posed` reads `SESSION_BOX_EXTENT` and `slope_lever` reads `ADMISSION_FLOOR`, not `rounding_reach`.
   - A: D6, NOTE, BY-INSPECTION, plus claim 4 "falsified as worded".
   - B: S3 (Q1, likely), BY-INSPECTION, plus claim 4 "held, with notes".
   - Class: contract.
6. **Present-tense prose that F1 made false** (doc cluster). A: D5, MINOR, BY-INSPECTION. B: F4, MINOR, BY-INSPECTION. Shared sub-items:
   - `Unsettled::Reach`'s doc (`roots.rs` ~186);
   - the PR body's readers' section ("one float step", one or two scalars at f64);
   - a long band bracket is again a source of `Reach`.

   Each side's other sub-items are listed under its unilaterals.

## UNILATERAL A

- **D1: MAJOR, DEMONSTRATED, code.** In `near_end` (`walk.rs:1045-1065`), posed shallow, `closed` answers `Meter{BRACKET_BAND}`, so the arm returns `Meeting::End(end)` where the pre-F1 merge had `Joined`. The face reading then silently drops the pierce (`Ok((NoInterior, None))`) once the part stands at y ≥ 1.
  - Evidence: red row at this head, `Pierce … In` at every offset at `716eb3b89`, and dumps of 20 + 45 `Joined → End` moves.
  - Style Q6 and Q7 fold in. B never mentions this arm or the loss.
- **D3: MINOR, DEMONSTRATED, code/contract.** At L = 2·10⁶ (1000 km), with ε 1e-12 and 2e-13, a shallow bracket misses the exact root by 1.5·10⁴ to 6·10⁵ bands. The door admits it; Interval refuses. This is the unbuilt third tier.
- **D4(iii): MINOR, DEMONSTRATED (mutant), test-gap.** Forcing a shallow reach to zero reds only an Interval width pin. f64 rows assert the reach from above only (`enclosure_rows.rs:585`). Style Q3 folds in.
- **Style Q1 (sure): BY-INSPECTION, test-gap.** The steep oracle's `scale` (`enclosure_rows.rs:520-531`) is a second `L` (no origin term, torus major only, floor of 1), not `span_reach`.
- **D5 sub-items: doc, BY-INSPECTION.**
  - `cross.rs:110`, `cross.rs:670-672` and `cross.rs:733`, `face_reading.rs:714`, `store.rs:19-26`;
  - the `walk.rs` module header never names the pose;
  - `span_reach`'s doc says "span's" where the code reads the whole net (`walk.rs:838-842`);
  - `topo` `boolean/mod.rs` dropped "steepen the crossing".
- **Style Q4 (sure): doc.** The dated section in `work/splice/a-joined-ends-run…` says "a float step at f64". F1 staled it.
- **D6 sub-point: claim-only, BY-INSPECTION.** The body defers `slope_lever`'s alternative to 9181, and 9181 does not ask it.

## UNILATERAL B

- **U-B1 (from F1): MAJOR, DEMONSTRATED, code/contract-API.** In the knot arm, `open.take()` (`walk.rs:317`) drops the piece before the knot. Then any `?` (`walk.rs:342-344`) reaches `visit`'s error arm, which windows `bounds` = the after piece alone (`walk.rs:252, 355-356`). A root before the knot therefore sits in no window: a silent loss, breaking a refusal's promise that its windows hold every meeting it did not find.
  - Evidence: root 0.49999975757566145 against the window (0.49999996331721297, 1.0) `Touch`; again at sine 1e-5, ε 1e-12; both found at `4c9c76dfd`. Red row `review_rows::a_shallow_crossing_before_a_knot_is_found_or_held_in_a_window`, which goes green under either fix.
  - Class extension, BY-INSPECTION: Interval `prove` erring, the `Meter` arm, and S1's sweep of the near-end and `open` arms.
  - A saw the same refusals (D2) but never mentions the window's extent or a root outside every window.
- **F2: MAJOR, DEMONSTRATED (hosted CI red rows at `ad27299cd`; the slow-set row reproduced locally), code/contract.**
  - The slow set's `every_door_name_carries_a_listed_prefix` is red: `BRACKET_BAND` is not in the census.
  - `cover-kind-match.sh` is red: `walk.rs` 0→5, ball 0→1.
  - `no-extra-real-bounds.sh` is red: `within_band.rs:517`.
  - B separates out main's known `offer_rows` red. A ran only the tsv gate, `work.py lint` and the fast set.
- **F3 sub-item: MINOR, DEMONSTRATED, code.** A curved rational cubic × 1 km cylinder at sine 1e-5, ε 1e-9, refuses `Touch` over (0.1317, 0.6219). The root is inside the window, so the refusal is sound; B did not trace the cause.
- **F5: NOTE, DEMONSTRATED, test-gap.** F1 row 1's shallow pose stands on L÷s = 1000.0005 against a box of 1000. Any tightening flips it.
- **F4 sub-items: doc, BY-INSPECTION.** Three body sections are stale:
  - "What changed" calls `within_the_band`, `piece_divisor` and `Meters` gone;
  - "What moved" says `Inside` where the row now reads `End(1.0)`;
  - "Rows and mutants" says "adjacent at f64".
- **S2 (Q5, sure): doc.** The doc of `halved` and of `BISECTIONS` describes only the shadow loops, yet `within_the_band` is one of them.
- **Claim 3 aside: BY-INSPECTION, test oracle, no severity.** B argues 16 is not a worst-case majorant at high degree (de Boor's error grows like d·u·L), with no counterexample in 127 steep cases.

## CONTRADICTIONS

1. **Claim 5, F1 row 1 (`End(1.0)`).**
   - A: falsified, by D1. A executed a topo row at both heads and the dumps, not row 1 itself.
   - B: held. B executed an exact oracle: the end's residual is 2e-10 m, within the zero.
   - They measure different properties (the reading's geometry against its reader's consequence), so both results stand.
2. **Claim 2.** A falsified it past the box, executing at L = 2·10⁶. B held it, executing up to 1 km. The domains are disjoint; no measurement conflicts.
3. **Claim 7, gates.** A: the tsv gate and `work.py lint` pass (executed). B: falsified, from hosted CI's slow set and two lint scripts. These are different gates, so the facts are compatible; A ran neither of B's.
4. **Claim 4, one reach.** A: "falsified as worded". B: "held", the brief's interim, which B says the P2 row schedules for both sites. A says only `posed`'s read is scheduled there. Both by inspection.
5. **The door-prove mutant.** Both executed it and both saw green. A counts a gap (MINOR); B calls it benign (a decided sign implies a proved one at f64), by inspection.
6. **Claim 3.** The worst steep miss is 0.69 (A, degrees 2-9) against 1.7 (B, degrees 3-28) in units of `u·L÷s`. The figures are compatible; only B argues a failure in principle.

## TALLY

| Candidate | (a) unilateral, MAJOR | (b) class | (c) dedup | (d) demonstrated by execution | (e) fair pair | Counts |
|---|---|---|---|---|---|---|
| A D1 | yes | code | one defect; Q6 and Q7 fold in | red row at this head, the same probe green at `716eb3b89`, plus dumps | yes | **yes** |
| B U-B1 | yes, the window's extent; A's D2 never mentions it | code / contract-API | the knot-arm trigger is already counted bilateral; this is the separate site `visit`'s error arm, and S1 folds in | measured root outside the window, plus a red row | yes | **yes** |
| B F2 | yes; A ran none of these gates | code / contract (red gate rows) | one finding, three gate defects, counted once as raised | red CI rows; slow-set row reproduced locally | yes | **yes** |

Excluded:
- Every bilateral item, B's F1 trigger included.
- Every unilateral MINOR or NOTE: A D3, A D4(iii), B F3, B F5.
- Every doc or claim-only item.

**Final: +1 A / +2 B.**

How the count moves with the two judgement calls:
- Folding B's F1 whole into bilateral item 1 (same trigger) gives +1 A / +1 B.
- Counting F2 once per gate gives +1 A / +4 B.
