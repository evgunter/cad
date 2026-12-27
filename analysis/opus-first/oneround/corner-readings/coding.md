# Blind correspondence coding: reviews A and B, head `53a61dc5`

Read: `A.md`, `B.md`, `instrument.md` (items 6 and 7). The code was not needed. Both verdicts: NOT-MERGEABLE-AS-IS.

**Counts (rated findings, deduplicated): 8 bilateral, 4 unilateral A, 3 unilateral B, tally 0.** Style is counted apart.

## 1. Findings listed

- **A (12):** MAJOR M1, M2, M3, M4. MINOR N1, N2, N3, N4, N5. NOTE T1, T2, T3. Style: 11 points (A-s1 to A-s11, in order).
- **B (10):** MAJOR F1, F2. MINOR F3, F4, F5, F6, F7, F8. NOTE F9, F10. Style: 15 points (S1 to S15).

## 2. Bilateral

| # | underlying defect | A | B | severity | note |
|---|---|---|---|---|---|
| 1 | `sheets` / `end_enclosure`: a cell inside a wide extent end reads as holding none of the face, so `Certified` | M1 | F1 | MAJOR / MAJOR | both executed, both call it a regression |
| 2 | `joint_box` asks the cell's size and not the joint enclosure's | M2 | F2 | MAJOR / MAJOR | both executed; both say the unit's own row cannot see it |
| 3 | `at_an_end` / `in_an_ends_enclosure`: a shared edge is still named inside an end wider than a joint | M3 | F3 | **MAJOR / MINOR** | A executed a false `Certified`; B executed the naming, "unsure of a false certificate" |
| 4 | `seam_start`: the window leaves out the seam's enclosure, so it is no superset | M4 | F4 | **MAJOR / MINOR** | both measured the short window; neither reached a body |
| 5 | Certifying-direction changes to the new readers red no fast row | N1 | F5 | MINOR / MINOR | shared mutants: seam window late, `joint_concedes` scaled, `rect_corners` side |
| 6 | `rect_corners`' stated premise ("wholly on the rectangle's side of the vertex") is false in the new case | N2 | F6 | MINOR / MINOR | both probed it; neither has a false certificate |
| 7 | Sentences left describing the old readings | N5 | F8 | MINOR / MINOR | shared: `injective.rs` `:90`, `:8841`, `:10614`, `:24742`, `:25065` |
| 8 | Newly filed tracker rows cite lines that are not the code named | N4 | F8, last bullet | MINOR / MINOR (B inside F8) | same defect kind, disjoint rows; see 5 |

One-sided instances inside bilateral groups (recorded, not counted again):
- Group 5, A only: `seam_start` answering the window unchanged, `end_enclosure` answering the plain bound. B only: `joint_box` asking one line, the `posed` flag (mutants 7 to 10), the window ending short, the sweep rows being on the slow list, the BODY's count of uncaught changes.
- Group 6, A only: `zero_of` rests on the same premise. (B lists `:10614` as a stale sentence, in F8.)
- Group 7, A only: `predicate-dimension-audit.md:1330`, four `work/` rows. B only: `clearance.rs:9046`, two `sweep` test docs.
- Group 4, A only: the BODY never says `seam_start` moves the window of every clearance question on a seamed face (under "Spec deviations", unrated, claim-only).

## 3. Unilateral

| finding | side | severity | class | executed | the other review |
|---|---|---|---|---|---|
| N3: `a_wide_end_reaches` passes a possible range to `meets_core`, which moves it with ends inward (an ulp, the unsafe way) | A | MINOR | code | no (read, "likely") | B's C5 says this reader stands; S2 notes that rounding directions differ and names no defect |
| T1: `joint_box`'s near-vertex condition is redundant | A | NOTE | code | yes (surviving mutant) | not mentioned; B's mutant 11 is another condition |
| T2: the shared-edge condition on the `at_an_end` clips is held by no row | A | NOTE | test-gap | yes (surviving mutant) | not mentioned; B's C3 discusses other conditions |
| T3: `every_withdrawn_tolerance_stays_withdrawn` fails in a direct run, on the base too | A | NOTE | test-gap (pre-existing) | yes | not mentioned; B's nextest run was clean |
| F7: the README's *Not yet* list omits the window-end reading the unit itself filed | B | MINOR | doc-or-claim | no (read) | partly touched by A-s9 and A's C6; see 5 |
| F9: notched bends cost more splits at `Interval` (430 against 261, and so on) | B | NOTE | code (cost) | yes (measured) | A's C7: "No walk counts were compared" |
| F10: a tube with a `±2e-5` shared line takes 200 s against 1.3 s | B | NOTE | code (cost) | yes (measured; base not run) | not mentioned |

By severity: A has 1 MINOR and 3 NOTE; B has 1 MINOR and 2 NOTE. **Neither side has a unilateral MAJOR.**

### Style

- **Corresponding (5):** the width condition scattered over five readers (A-s1 = S1); whole-turn copies enumerated three ways (A-s2 = S2); `turned` a second name for `wrap_by` (A-s3 = S5); `line_ranges` and `line_cores` duplicated (A-s4 = S4); `if if b.posed` (A-s6 = S6).
- **B's style matching A's findings (2):** S12 (`d` and `half` held equal) is stated in A's M2; the wrong-first-sentence half of S3 is A's N5. The length of the module doc is B only.
- **A only (6):** s5 tuples for fields, s7 two claims in `line_on_side`'s boolean, s8 "Main's slack", s9 `seam_start`'s doc states an unmet principle, s10 the redundant filter in `cut_at`, s11 a test close to a restatement.
- **B only (8):** S7 `posed` told twice, S8 fixture churn, S9 `facts.is_none()` as a flag, S10 the double test in `end_enclosure`, S11 `at_floor`, S13 history in test docs, S14 spliced lines, S15 `line_cut`'s skip reason.

## 4. Tally

**Empty.** The criteria applied:
- (a) fails for every finding: all six MAJOR ratings (A's M1 to M4, B's F1 and F2) sit in bilateral groups 1 to 4.
- (b), (d): not reached. (c): groups 1 to 4 share one cause by both reviews' account; counted as one or as four, the tally is the same. (e): taken as fair, as instructed.

Near misses:
- **M3 / F3** and **M4 / F4**: code, executed, MAJOR for A only, but B raised each as a MINOR. Severity divergence, not unilateral, so (a) fails.
- **N3**: unilateral and code, but a MINOR and by inspection: (a) and (d) fail.
- **F7**: unilateral, but a MINOR, doc-only and read: (a), (b) and (d) fail.
- **T1, T2, T3, F9, F10**: unilateral and executed, but NOTEs: (a) fails.

## 5. Where I was unsure

- N4 against F8's last bullet: the rows named are disjoint; coded bilateral as one defect kind from one cause. Coded apart, it is 7 bilateral, 5 unilateral A, 4 unilateral B.
- F7 against A-s9 and A's C6: A says that `seam_start`'s principle is not met, but never that the README omits it; coded unilateral B.
- N3 against S2: B sees the inward and outward difference as a naming matter and passes the reader; coded unilateral A.
- Group 5: the mutant sets overlap only in part; coded as one test-gap and not split by mutant.
- T3: a pre-existing failure outside the diff; kept as a finding because A lists it as one.
- None of these choices changes the tally, since none involves a MAJOR.

## The read of the delta (2026-12-26 and 27), frozen head `4f111f1a35`, one brief for both

- R1 (B), `6dc60905c9`: NOT-MERGEABLE-AS-IS; 1 MAJOR, 0 MINOR, 2 NOTE. MAJOR M1, DEMONSTRATED at the departure: a side left open inside a thin line certifies crossings all along the line. TAKEN.
- R2 (A), `3335c1ebd9`: NOT-MERGEABLE-AS-IS; 1 MAJOR, 2 MINOR, 1 NOTE. MAJOR D1, DEMONSTRATED at the departure: a clip drops face behind an edge left unread. TAKEN. D2, D3, D4 TAKEN.
- Correspondence by the orchestrator (not blind): both MAJORs are unilateral. D1 stood in `83a679031f` too, by R2's reading, and neither review of that head raised it. On the touch of `vacuous` the two disagree: R1 reads that it hides nothing but for a line that the ball does not list, and R2 demonstrates that line (D2).
- This round is a re-review after a fix pass, by the same two agents, and not a pair on the first head.
- Both were sent the same correction by message during the read (the README's sentence is leaving the rule).

## The last reads (2026-12-27), frozen head `61aeba0e82`, one brief for both

- R1 (B), `67c5cd0c32`: NOT-MERGEABLE-AS-IS; 1 MAJOR, 0 MINOR, 2 NOTE. MAJOR L1, DEMONSTRATED at the departure on a made boundary: a cell full of the face reads empty, since the cover claims a wide end, or a joint's, whole to a cell far from the vertex. TAKEN, as are L2 and L3. M1 and M3 of the read before cured, M2 cured in part.
- R2 (A), `b1d7f08744`: NOT-MERGEABLE-AS-IS; 1 MAJOR, 1 MINOR, 1 NOTE. MAJOR N1, DEMONSTRATED on a made cell, on main too: an edge named at its joint clips the face over the cell's whole width. TAKEN, as are N2 and N3. D1 to D4 of the read before cured.
- Correspondence by the orchestrator (not blind): the MAJORs are at two sites and unilateral each way; they share one cause, a joint's box read along one axis, by the orchestrator's reading and by neither review's. L1's first way (a wide end) is R1's alone.
- Neither reached a body. Each was dispatched to its own earlier session.
