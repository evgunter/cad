# PR-9610: blind coding of A.md against B.md

Inputs read: `A.md`, `B.md`, and rules 5-7 of `docs/SECOND-REVIEWER-PROTOCOL.md`. Nothing else.
This file records what the reports say. It does not judge whether a finding is correct.

Coding rules used here:
- Each row is one underlying defect. When one labelled finding covers several defects, it is split, and the row says so.
- A row is tallied at the higher of its two severities. The "agree?" column says whether the two labels match.
- If one report gives a finding a severity label and the other raises it only as a style bullet, the row is BILATERAL (cross-tier). Sev for the style side is written "style", and the labelled side counts as higher.
- Evidence: DEM means DEMONSTRATED, INSP means BY-INSPECTION. When a report gives no label, the column describes the support it states, such as a measurement, a pushed row or a read.

## 1. Verdicts and self-labelled counts

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR | 0 ("No MAJOR") | 2 (M1, M2) |
| MINOR | 6 (M1-M6) | 7 (1-7) |
| NOTE | 7 (N1-N7) | 9 bullets |
| Style bullets | 13 (Q1-Q8 exercised) | 10 (Q1, Q3-Q8 exercised; Q2 found nothing) |
| Rubric: idiom / tests / doc honesty | 4 / 3 / 3 | 4 / 2 / 3 |
| Silent spec deviations | session-box ask at placement and placed graft; tour cost; two untraced claims | session-box ask at placement and placed graft; comparison at Dual64 only and by refusal kind only |
| Rows pushed | 3 | 4 topo rows + 4 editor-core rows |

## 2. Findings at MAJOR / MINOR / NOTE, de-duplicated

| # | Finding | Raised as | Coding | Sev A | Sev B | A ev. | B ev. | Agree? |
|---|---|---|---|---|---|---|---|---|
| F1 | A dual build still asks the session box of the dual body, through `Deref`, at `framed.rs:447` `asked_where_it_stands` and `combine.rs:389` `graft_placed`. The result is a silent deviation from "Deleted here", the move row closed while this instance is still open, the guard list or "holds by type" overclaimed, and the test file's doc wrong. | A M1; B M1 (also B NOTE "Tracker ... except the move row (M1)"; both reports' silent deviations) | BILATERAL | MINOR | MAJOR | DEM | DEM | No, B higher |
| F2 | The node-for-node row cannot see a refusal by a dual's own finish gate. All 5 refusing nodes are session-box or poison, the row compares refusal kind only, and gate-skip mutants stay green on it. | A M3 (`skip_join`/`skip_volume` bullet); B M2 (bullets 1-2, plus the `skip_box` mutant). Split from both. | BILATERAL. The scope differs: A says `over_base::rows` kills `skip_join`/`skip_volume`. B says its `skip_box` is green on `over_base::rows` too, and that "a dual gate that skips a check" is red under nothing. The mutants are different. | MINOR | MAJOR | DEM | DEM | No, B higher |
| F3 | Dropped-record mutants live: a dual's finish hands the base no contact records (A `drop_contacts`, B `drop_records`), and a `⊔` graft drops its carried records (`drop_carried`, in both). | A M3 (bullets 1-2); B M2 (bullet 3). Split from both. | BILATERAL | MINOR | MAJOR | DEM | DEM | No, B higher |
| F4 | `drop_rows` (the copy stores no chart row) is green everywhere. No row shows a dual's stored row image being gated. | A M3 (bullet 3). Split. | UNILATERAL-A | MINOR | - | DEM | - | - |
| F5 | `no_flush` (a dual's flush answers empty) is green across both fast sets, the PR's slow rows and the 66 editor-core slow dual rows. | B M2 (bullet 3). Split. | UNILATERAL-B | - | MAJOR | - | DEM | - |
| F6 | `nomove_dual`: no topo row caught a pair's move that leaves the dual body unmoved before the reviewer's row. | A M3 (bullet 5). B states it only under "Rows pushed" ("no topo row was"), with no label. | UNILATERAL-A. B overlaps partly, outside its labelled findings. | MINOR | - | DEM | (row only) | - |
| F7 | "Finding for finding" is false on a lifted-corner brick: the base names 4 findings, the dual names 1, because the copy stops at its first refusal. A also says `NotFinished`'s "every finding ... none folded" doc does not hold at a dual. | A M2; B MINOR 1 (also B rubric doc honesty) | BILATERAL. The details are compatible: A says the dual's 1 finding is byte-equal to the base's for that edge, and B says it is "not the base's first". | MINOR | MINOR | DEM | DEM | Yes |
| F8 | Seven of `CopyOutError::finding`'s eight arms are unpinned (mutant `swap_all_but_edge` stays green). | B MINOR 3 | UNILATERAL-B. A read the same arms and found the mapping right ("each maps to the variant `validate.rs` raises"). B says the same of the mapping. A did not address pinning, so this is not coded CONTRADICTED. | - | MINOR | - | DEM | - |
| F9 | A far brick carried to x = 2000 and then finished refuses on a different finding at a dual: f64 gives `OutsideSessionBox{walls}`, Dual64 gives `EdgeCertification`. The copy's edge door shadows the base's box check. | B MINOR 2 | UNILATERAL-B (see section 6 for a possible CONTRADICTED reading against A N7) | - | MINOR | - | DEM | - |
| F10 | The dispatch's premise is wrong: f64 does not build the far brick either. The edge door refuses it at all four scalars. | A M6 (bullet 2); B NOTE (claim 5) | BILATERAL | MINOR | NOTE | DEM | DEM (pushed row) | No, A higher |
| F11 | The body's reader count ("121 lines in 30 files") understates the `Deref` surface, which other spellings reach as well. | A M6 (bullet 1); B MINOR 5 | BILATERAL. The re-counts differ: A gets 113/25 and 260/41, B gets 99/25 and 161/36. | MINOR | MINOR | DEM | measured (grep), no label | Yes |
| F12 | The cost ratio of 1.17 does not reproduce or is unguarded (A 1.19, B 1.23-1.26). The probe's doc says `--release` and the body's command does not. | A N2 (also A style Q6); B MINOR 6 | BILATERAL | NOTE | MINOR | measured | measured | No, B higher |
| F13 | The PR's sweep left stale doc prose. A lists 9 passages. B's style bullets give `copy_out.rs:36-38` and `census.rs:8286` (both shared with A), plus `finish.rs:705` and `validate.rs:10085`, which A does not list. | A M4 (also A style Q4); B 4 style bullets (also B rubric "stale text below") | BILATERAL (partial, cross-tier) | MINOR | style | INSP | INSP | No, A higher |
| F14 | The unit owed a cost measurement on the tour. It was neither done nor filed, and it is missing from the deviations. | A M5 (bullet 1) | UNILATERAL-A | MINOR | - | INSP | - | - |
| F15 | The PR neither traced nor filed claims 11b/11c. B names only the 11c residue ("the nested nominal build") as unfiled. | A M5 (bullet 2); B NOTE (Tracker, "Unfiled residue") | BILATERAL (partial: B covers 11c only) | MINOR | NOTE | INSP | INSP | No, A higher |
| F16 | The unit asked for the list of fixtures that now refuse (53 files). Only three are listed. | A M5 (bullet 3) | UNILATERAL-A | MINOR | - | INSP | - | - |
| F17 | The changed census assertion in `r2_m10_di_probes` cannot fail on content, because it compares empty lists (`no_census` stays green). | B MINOR 4 (also B M2, the `no_census` mention) | UNILATERAL-B | - | MINOR | - | DEM | - |
| F18 | Hosted coverage gaps: demos/tour, interval and the python suite were skipped, and the slow set ran only the tests the diff adds or edits. | B MINOR 7 | UNILATERAL-B. A's "Executed" section states the same facts but does not raise them as a finding. | - | MINOR | - | read of hosted runs, no label | - |
| F19 | Claim 4: the cause of `cut_cylinder`'s finish count is confirmed. | A N1; B NOTE (claim 4) | BILATERAL | NOTE | NOTE | measured (mutant) | trace | Yes |
| F20 | Claim 3: `evaluate_unbound` runs as a bound run does, it is only under `test-support`, and the gates pass. | A N3; B NOTE (claim 3) | BILATERAL | NOTE | NOTE | INSP ("read, not executed") | DEM (pushed row) | Yes |
| F21 | Claim 11c: a dual build of a traced profile runs a nominal f64 pass inside itself. A adds that a point box off the nominal diverges. B adds 4 finishes against 2, an unpinned exception in the finish-count row. | A N4; B NOTE (claim 11c) | BILATERAL | NOTE | NOTE | INSP (helper) | DEM (pushed row) | Yes |
| F22 | Claim 11b: one consumer, the sphere extent scan at `ops.rs:~7753`, goes on past a refused section-pair verdict. | A N5 | UNILATERAL-A | NOTE | - | INSP (helper) | - | - |
| F23 | `Replay` is a box leaf only by convention of its bounds. `Replay<Dual64>` names a type that nothing constructs. B confirms only that the constructors are `pub(crate)` and that `Replay` is `Leaf` only at Interval and Sym. | A N6; B NOTE (claim 1) | BILATERAL (partial: B confirms the fact, A raises the convention) | NOTE | NOTE | INSP | INSP | Yes |
| F24 | The claim-5 checks-3-to-6 row is red under nothing A ran, but reads right. | A N7 | UNILATERAL-A. B MINOR 3 says `swap_edge` is red under this row, which is a different mutant and not a contradiction. | NOTE | - | INSP | - | - |
| F25 | A dual's derived `⊔` could refuse where f64 carries. 0 nodes part, at Interval too. | B NOTE | UNILATERAL-B | - | NOTE | - | DEM (pushed row) | - |
| F26 | A gather at a dual copies its aggregate out twice (`flush_at_rest`, then `finish_assembled`). | B NOTE | UNILATERAL-B | - | NOTE | - | INSP | - |
| F27 | Claim 10: the split's `Pieces(Crossing|Overlapping)` refusal is now reached by no verb-level row. | B NOTE (also B style `hollow_island.rs:413`) | UNILATERAL-B | - | NOTE | - | INSP | - |
| F28 | Tracker: the pcert row credits "the switch's review", when the author found it. | B NOTE (Tracker) | UNILATERAL-B | - | NOTE | - | INSP | - |

How the split labels map:
- A M3 is split into F2, F3, F4 and F6. Its bullets on `drop_joints` and `drop_nullfaces` (red, so no gap) and on "base finish not run" (unbuildable by type) report no defect. B M2 says the same of "base finish not run".
- B M2 is split into F2, F3 and F5. Its `no_census` mention is folded into F17.
- A M5 is split into F14, F15 and F16. A M6 is split into F10 and F11.

## 3. Style findings

Bilateral:
- `standing()` in the editor-core gate test cuts a refusal's `Debug` text to its first word or token (A Q7; B, test-file bullet).
- `over_base.rs:16-23`, the restated tier-3 premise, is true only of some pairs. The reasons differ: A says it holds after a move only by convention, and B says it does not hold for a leaf pair at an Interval base (A Q2; B).
- The pair's two halves are not tied by type. A: `OverBase<S, B>` leaves `B` free. B: `OverBase::new` takes any two halves at ten sites. This is a partial match (A Q7; B, `over_base.rs:65`).

A-only:
- Q1, `over_base.rs:179-238`: `FinishedBody` and `LeafBody` repeat `into_body`, `records` and `moved_by` line for line.
- Q1, `props.rs:10019-10125`: eight spellings of `Arc::new(OverBase::new(..))`, and `finish_completed` and `leaf_completed` differ in one call.
- Q1: a dual has two copy-outs of one operand in play, the finish's and `roles_at_base`'s. The PR files it.
- Q2/Q5, `over_base.rs:9-11`: the promise "every verdict ... is the base's" is broken by M1. The doc passage is A's; F1 is bilateral.
- Q3, `...rs:147`: `refused >= 4` holds over 5 refused nodes, a weak assertion.
- Q3, `over_base.rs:386-391`: `any(OutsideSessionBox)` after an equality adds nothing.
- Q7: `CopyOutError::finding` scans every face per call.
- Q8: `stored_differences` compares records by `Debug` text. This shape predates the PR.

B-only:
- `props.rs:10085-10086`: a finished leaf and its body become two `Arc`s at a dual, where f64 shares one. A M4 cites a stale doc at `finish.rs:557-560` on the same allocation fact, but A raises the doc, not the code.
- `hollow_island.rs:413`: `every_verb_refuses...` now calls no verb.
- A dual's `finish` runs tiers 1 and 2 and row completion on the dual body before any copy, and `moved_dual` can refuse on the dual's own completion. These are refusals decided off the dual body that the guard list omits. It is related to F1 but is another door.

Absorbed into section 2, not counted here:
- A Q4 (stale passages) and B's four stale-doc bullets go to F13.
- A Q6 (the unguarded 1.17 figure) goes to F12.

## 4. Tally

| Level | Bilateral | Unilateral-A | Unilateral-B | Severity agreement |
|---|---|---|---|---|
| MAJOR | 3 (F1, F2, F3) | 0 | 1 (F5) | 0 of 3 bilateral agree. B is higher on all 3 (B MAJOR, A MINOR). |
| MINOR | 6 (F7, F10, F11, F12, F13, F15) | 4 (F4, F6, F14, F16) | 4 (F8, F9, F17, F18) | 2 of 6 agree (F7, F11). A is higher on 3 (F10, F13, F15), B is higher on 1 (F12). |
| NOTE | 4 (F19, F20, F21, F23) | 2 (F22, F24) | 4 (F25, F26, F27, F28) | 4 of 4 agree |
| Style | 3 | 8 | 3 | - |

Evidence on the MAJOR rows: all four are DEM on the side that raised them. A also has DEM for F1, F2 and F3.

## 5. Tally candidates

There is one unilateral MAJOR:
- **F5 (UNILATERAL-B, MAJOR, DEM):** `no_flush`, a dual's flush answering empty, is green across both fast sets and the 66 editor-core slow dual rows. It exists only because B M2 was split (see section 6).

## 6. Alternative dedup readings

- **Fold F5 into F3.** B M2 groups `no_flush` with `drop_records` and `drop_carried` under "a copy-out that drops a record". Read as one "dropped-record mutants live" defect, F5 becomes part of bilateral F3. MAJOR would then be 3 bilateral, 0 unilateral, and there would be no tally candidates.
- **Keep B M2 whole.** If B M2 stays one finding (F2 + F3 + F5), it is still bilateral with A M3 at A MINOR vs B MAJOR. MAJOR would then be 2 bilateral (F1, M2), 0 unilateral, and there would be no tally candidates. A M3's F4 and F6 would stay unilateral-A MINOR either way.
- **Merge F2 and F3** into one "the rows cannot see a dual gate or copy defect" finding. The MAJOR bilateral count drops by one, and nothing becomes unilateral.
- **The two `skip_box` mutants.** A's `skip_box` (every base ask at a dual answers Ok) makes two node-for-node documents part. B's `skip_box` (the base's finish, called from a dual's, skips the box) is green on that row. The mutants differ in scope, so this is not coded as a contradiction. Read as the same mutant, it would mark F2 as disputed on evidence, but it would still be bilateral.
- **F9 against A N7 (not a MAJOR line; recorded for completeness).** If A N7's claim-5 row is the same far-brick scenario as B MINOR 2, F9 becomes CONTRADICTED. A says the row "reads right: the base door refuses, the dual door mints, both finishes refuse `EdgeCertification`. Nothing is left of that row." B measured f64 `OutsideSessionBox{walls}` against Dual64 `EdgeCertification`. The setups as described differ: A has a dual door that mints, and B has a brick carried as an image and then finished. That is why it is coded UNILATERAL-B.
- **F6 as bilateral (not a MAJOR line).** If B's "Rows pushed" text ("no topo row was") counts as a finding, F6 becomes bilateral with A at MINOR and B unlabelled.
