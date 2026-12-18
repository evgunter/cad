# PR 9591: coding of reviews A and B

Sources read: `A.md` and `B.md` in this directory, nothing else.

Ids use each review's own labels and numbers. A: MAJOR 1-2, MINOR 3-7, NOTE 8-11
(written A-M1, A-m3, A-N8 ...). B: F1 MAJOR, F2-F9 MINOR, F10-F14 NOTE (written B-F1 ...).
Style items are set aside: A's "Style" section, B-F14, and B's style long tail.

## 1. Every finding, coded

| Id | Sev | Finding (short) | Class | Shown by | Code | Partner / notes |
|---|---|---|---|---|---|---|
| A-M1 | MAJOR | Torus `step_jet` divides by rho with no guard near the axis. F''' comes out as noise, a cell is wrongly read clear, and main's right answers become `ImpossibleCount` refusals | code | executed: jet probe (F''' read 0.0 vs true -3.0e1 etc.); 26 false-clear cells; aimed rows head 133/400 `refused/INVARIANT` vs base 0/400; 20,000 random rows, 6 `ImpossibleCount` | **BILATERAL** | B-F11 (NOTE, by inspection). Severity MAJOR vs NOTE. Contradiction at claim level: A says C1/C4/C6 are falsified, B says C1 stands. B's axis family (offsets 0-1e-3, not aimed at a first-cut middle) saw nothing |
| A-M2 | MAJOR | An arc that starts on the torus 3e-4 to 1e-2 m past a shallow crossing: main refused it, the head answers with no meeting at the start (`run_on` reads false for both "off" and "budget out") | code (+ the PR's C5 reading) | executed: `review_slack_end_c7`, base vs head, 8 stand-offs | **BILATERAL** | B-F1 (MAJOR). Same severity. The numbers agree (switch between 2.9e-4 and 3.16e-4; delta at start -4.47e-13). B is only "likely" that it is a defect rather than the rule's intent. B adds that the restated row's assertion pins the omission |
| A-m3 | MINOR | One certified Miss of main (sphere/wall graze, depth = K eps) is now refused as `Tangency` | code (claim "0 refused") | executed, both sides | **BILATERAL** | B-F4 (MINOR; 18 whole-turn + 3 sub-arc rows of the same band-edge class). No contradiction |
| A-m4 | MINOR | `conic_torus_*` and `ring_floor` are still exported, with no production caller (SILENT) | code / contract-API | grep | **BILATERAL** | B-F5 (MINOR). B adds facets A lacks: roster `ROOT_SLACK` names, `window_rows` `RootSlack` row, unused `_span`, torus arm of `ConicDistance::fourth` reached only by tests |
| A-m5 | MINOR | Module docs describe the removed machinery. The line-114 spine-guard sentence is untrue on a torus | doc | read | **BILATERAL** | B-F6 (MINOR). The line-114 facet is A-only and belongs to A-M1 |
| A-m6 | MINOR | Rows restated so they cannot fail: stale name `a_root_the_band_cannot_place_is_not_certified`; `Meter` rows loosened to any `Ok(Err(_))`; near-gap row checks with the kernel's own f64; no `UnchargedJet` row (M9 survived); no near-axis row | test-gap | read + mutant M9 survived | **BILATERAL** (two defects) | (i) the weakened rows map to B-F9 (MINOR), sharing the near-gap f64 row; the stale name and the `Meter` loosening are A-only facets. (ii) `UnchargedJet` unpinned maps to B-F7 (MINOR). (iii) The no-near-axis-row facet belongs to A-M1 |
| A-m7 | MINOR | The battery claim has no mechanical guard. The sixteen-value pin covers only four fixed poses | test-gap / claim | M2 turned the pin red | **BILATERAL** (partial) | B-F3 (MINOR): the pin's four poses are not the worst, measured up to 2.78e-2 of the floor against the row's 1e-2. The shared defect is that the pin covers too few poses. B's "the doc's 'worst' figure is wrong" is a B-only facet |
| A-N8 | NOTE | Roots more than K eps off the surface on circles outside the box | code (out of scope) | executed | **BILATERAL** | B-F10 (NOTE; 1.26-1.32e-12 m off at eps 1e-12, outside the box). Same class; the measured magnitudes differ |
| A-N9 | NOTE | `conic_oracle::settled` fails spuriously at eps 1e-12 on large carriers | test (oracle) | executed (23 rows) | **UNILATERAL A** | B-F9 says `settled` passes vacuously when both sets are empty, which is a different defect |
| A-N10 | NOTE | `degree = 2` drops the harmonics added by an off-orthonormal stored frame (~1e-16) | code | derived | **UNILATERAL A** | B measures harmonics above the degree for generic conics as C2 evidence, not this frame effect |
| A-N11 | NOTE | Mutant M5, bisecting on delta instead of the residual, is equivalent | test-gap | executed (0 red in A's set) | **BILATERAL** | B-F2 (MINOR). Severity NOTE vs MINOR. **Contradiction**: A calls the mutant equivalent; B's M6 (the same mutation) turns 2 rows of sweep `germ_circle_torus` red, so it is not equivalent and is unpinned only inside the gate's `geom-brep` set. A's mutant runs did not cover sweep |
| B-F1 | MAJOR | Restated slack-end row pins a certified answer missing the start meeting | code | executed, base vs head | **BILATERAL** | = A-M2 |
| B-F2 | MINOR | Bisect-on-delta mutant survives `geom-brep`; its only pin ran nowhere in the hosted job | test-gap | executed | **BILATERAL** | = A-N11 (contradiction noted there) |
| B-F3 | MINOR | The sixteen-value pin does not hold its threshold away from its four poses | test-gap / doc | executed probe (672 poses) | **BILATERAL** (partial) | = A-m7 |
| B-F4 | MINOR | 18+3 rows main answered Miss are now refused `Tangency` at the band edge | claim / code | executed | **BILATERAL** | = A-m3 |
| B-F5 | MINOR | "What goes" is partly still there (SILENT) | code / contract-API | grep | **BILATERAL** | = A-m4 |
| B-F6 | MINOR | Module docs describe the removed method | doc | read | **BILATERAL** | = A-m5 |
| B-F7 | MINOR | `UnchargedJet` has no row and is a runtime check where a type could say it | test-gap / contract-API | grep (a mutant was not run by B; A's M9 survived) | **BILATERAL** | = A-m6(ii). The type-level remedy is B-only |
| B-F8 | MINOR | No door row notices an understated fourth-derivative bound (M1, M3, M10 are killed only by a unit row) | test-gap | executed mutants | **UNILATERAL B** | A records similar mutant counts in its table (M7 kills 1 unit row) but raises no finding. Tension: A's M1 ("M4 halved") is killed by a `circle_torus::in_band_sweep` door row, while B's M1 is killed by the unit pin only |
| B-F9 | MINOR | Weakened or near-vacuous rows (far-frame `answered >= 12`; near-gap f64 `hypot`; `settled` vacuous on empty sets) | test-gap | read | **BILATERAL** | = A-m6(i). The far-frame row and `settled`'s vacuity are B-only facets |
| B-F10 | NOTE | Certified roots ~1.3e-12 m off at eps 1e-12, outside the box | code (out of scope) | executed | **BILATERAL** | = A-N8 |
| B-F11 | NOTE | Torus step jet divides by rho and g with no guard; ill-conditioned near the axis; nothing found in the battery | code | BY-INSPECTION | **BILATERAL** | = A-M1 (edge case, section 4) |
| B-F12 | NOTE | A stored root's parameter differs by 1.4e-8 rad between two arcs of one carrier | code (as designed) | executed | **UNILATERAL B** | |
| B-F13 | NOTE | `steps_the_quartic()` is a kind match spelled as an `Option`; disclosed | contract-API / near-style | read | **BILATERAL** (weak) | A names the same item in "Spec deviations" ("reported, filed") without a severity. Under "never mentions it at any severity" that mention counts |
| B-F14 | NOTE | Small structure (parallel `Surface` enum, double spellings, placeholder `fourth`) | style | — | set aside (style) | Mirrors A's Style Q2/Q5 |

## 2. Counts after dedup

Dedup unit: one underlying defect. A-m6 splits into two defects (weakened rows; `UnchargedJet` unpinned). B-F14 is style and excluded.

- **Bilateral: 11 defects.**
  1. axis jet (A-M1 / B-F11): **MAJOR vs NOTE**; contradiction on C1.
  2. slack end (A-M2 / B-F1): MAJOR / MAJOR.
  3. band-edge Miss refused as `Tangency` (A-m3 / B-F4): MINOR / MINOR.
  4. kept exports (A-m4 / B-F5): MINOR / MINOR.
  5. stale module docs (A-m5 / B-F6): MINOR / MINOR.
  6. weakened rows (A-m6(i) / B-F9): MINOR / MINOR.
  7. `UnchargedJet` unpinned (A-m6(ii) / B-F7): MINOR / MINOR.
  8. sixteen-value pin's narrow poses (A-m7 / B-F3): MINOR / MINOR (partial overlap).
  9. out-of-box roots off the surface (A-N8 / B-F10): NOTE / NOTE.
  10. bisect-on-delta mutant (A-N11 / B-F2): **NOTE vs MINOR**; contradiction (equivalent vs killed in sweep).
  11. `steps_the_quartic` (A spec-deviation line / B-F13): **unlabelled vs NOTE**.

  Severity divergences: 3 (items 1, 10, 11). Contradictions: 2 (items 1 and 10).
- **Unilateral A: 2.** MAJOR 0, MINOR 0, NOTE 2 (A-N9, A-N10).
- **Unilateral B: 2.** MAJOR 0, MINOR 1 (B-F8), NOTE 1 (B-F12).

## 3. Tally

**Tally = 0.**

A finding enters the tally only if it is UNILATERAL and raised as MAJOR. Each review raised two or fewer MAJORs, and all of them are bilateral:

- A-M2 and B-F1 are one defect, MAJOR in both reviews. It fails (a).
- A-M1 has a partner, B-F11 (a NOTE), so under the ruling in section 4 it fails (a). It meets (b) (code), (c) (one defect) and (d) (measured wrong values: F''' read 0.0 against a true -3.0e1; head 133/400 `refused/INVARIANT` against base 0/400; a red probe).

**Sensitivity.** If the edge case were ruled the other way (a NOTE by inspection does not count as a mention), A-M1 would be the only tallied finding: **tally = 1 (A-M1)**, meeting (a) through (d) as above.

(e) Fair pair:
- Neither review says the review itself was interrupted or truncated. Both give a complete verdict, findings, claims table and appendices.
- Partial runs:
  - A: its worker was restarted while `germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body` was still running after 1,740 s. That row is not finished and was not compared with base. A ran no mutants against sweep.
  - B: a full debug `geom-brep` run stopped at 1,972 passed, and a wider sweep run stopped at 68 passed, both unfinished.
- Neither partial run bears on a MAJOR. A's missing sweep mutant runs are why A coded the bisect-on-delta mutant as equivalent (item 10).

## 4. Edge-case ruling

The case: A-M1 is raised as MAJOR and demonstrated, and B mentions the same site and mechanism only as a by-inspection NOTE (B-F11: "the torus step jet divides by rho and by g with no guard ... near the axis F'' and F''' are ill-conditioned").

**Ruling: BILATERAL, with severity diverging (MAJOR vs NOTE).**

- The instrument codes a finding UNILATERAL only when "the other never mentions it at any severity". B-F11 is a numbered finding at NOTE severity, at the same `file:line` (`step_jet`, l. 372), and it names the same underlying defect: division by rho without a guard, with the jet ill-conditioned near the axis. "At any severity" includes NOTE, and nothing in the instrument discounts a mention for being by inspection. Demonstration is a test in (d), which applies only after (a).
- What B misses is the consequence. B's battery did not reach the regression A measured, and B calls the site unreachable in practice ("unsure whether a reachable pose reads a NaN into a decision"). That is a severity divergence plus a claim-level contradiction: A says C1 is falsified, B says C1 stands. It is not an absence.

## 5. Caveats

- **Partial overlaps coded bilateral.** For A-m7 / B-F3, A-m4 / B-F5 and A-m6 / B-F9, each side carries facets the other lacks:
  - B-only: the doc's "worst" figure is wrong; roster names, the `window_rows` row and `_span`; the far-frame row; `settled`'s vacuity.
  - A-only: the stale test name; the `Meter` rows loosened to any error.

  All of these are MINOR, so a different split moves the unilateral MINOR counts but not the tally.
- **B-F13 is coded bilateral only through an unlabelled line** in A's "Spec deviations". It is close to style and describes a disclosed, non-defect item. Coding it unilateral or style would add one unilateral B NOTE, or remove one bilateral item.
- **Mutant numbering differs between the reviews.** A's M5 is B's M6 (bisect on delta); A's M1 is "M4 halved" and B's M1 is "torus `step_fourth` halved". I matched mutants on what they change, not on their labels.
- **B-F8 vs A's mutant table.** B-F8's claim that no door row notices a halved torus sum sits in tension with A's M1 being killed by a `circle_torus::in_band_sweep` row. That may be a different filter or row set, and it is not resolved here.
- **A-M2 / B-F1 is a defect-vs-intent dispute.** B rates it a defect only "likely": if the PR's reading of the end rule is ruled right, B would demote it to a MINOR about the row's doc. It is bilateral either way.
