# ATREST — log

- 2026-10-22 — Opened by INTENT's split (Ev approved it in chat: "this split sounds good!"). Fourteen rows moved from `work/intent/` by `git mv`, keeping their ids and bodies: stage 4 I and 5 C with their closers, and the record-design residue. INTENT's census face-pair unit stays INTENT's while its lane is in flight. No orchestrator yet.
- 2026-10-23 — The INTENT orchestrator (`session_01ErHpqNBTJdZAB9DbuaLNnJ`) holds ATREST while INTENT's stage chain runs. Stage 4 I, `mates-declare-no-contact`, is dispatched now that the census face-pair unit (PR #5605) has merged. It is on branch `atrest/mates-declare-no-contact`, and its tier is decided at review. (INTENT orchestrator)
- 2026-10-24 — Stage 4 I (PR #5637) is at review. Tier: dual (letter M: it deletes the mate mint, and every contact between copies is now recorded at the door). Arm byte 190, drawn 2026-10-24T01:00Z, mod 3 = 1: sequential. Review 1 (FULL) is `session_015LF6cs7mEJZjgYLptS1i7o` on frozen `66278f1e`. `gate ok` is red only on main's teapot 1e-12 row (ISO's). D′3 (#5636) retires the gather this unit re-wires, so whichever lands second merges the other.
- 2026-10-24 — Stage 4 I (#5637), review 1 (`session_015LF6cs7mEJZjgYLptS1i7o`, frozen `66278f1e`): NOT-MERGEABLE, 1/4/8 (+style).
  - **MAJOR (executed, head against base):** six slow-set id pins go red, ids only after a mate. The lane validated with `--profile ci` only.
  - **MINORs:**
    - a wrong-sense mate sinking one copy fully into another now assembles Ok with zero interference. Base refused it. The older gap: unmated coincident volumes certify on base too, and goes to stage 5 B, P1;
    - a Python row that cannot fail;
    - two tour doc errors.
  - **NOTEs:** the sense check in `stated_by_a_mate` is uncovered (its mutant survives); spec §9's "473 lines" is stale.
  - **Next:** the fix list went to the lane (`session_019tRXC73J6ZavA9dQrrqHbE`) at 03:28Z. The sequential arm's MAJOR means **review 2 runs on the fix-pass head**: same claims plus the adjudicated findings, the whole unit. Then the row (`arm: sequential`, letter M, byte 190) and the merge. D′3 (#5636) builds its census door on this merge, so message its lane when it lands.
- 2026-10-24 — Stage 4 I (#5637): the fix pass landed at `c8ce05f1fa`, green. Review 2 (sequential arm, FULL, the whole unit plus confirming review 1's adjudicated fixes and the whole slow set at three ε) is `session_017MTZg7n4cWyuUCBbypijpe`, on that frozen head. After it come the row (`docs/dual-review-log/rows/PR-5637.md`: arm sequential, letter M, byte 190; review 1 1/4/8, MAJOR the six slow-set id pins; review 2 per its report) and the merge. Then message D′3's lane (`session_017HwxSpesEsgKsHjvrj6TyM`).
- 2026-10-24 — **Stage 4 I (#5637) merges.** The sequential arm ran in order:
  - review 1 was NOT-MERGEABLE, with one MAJOR: six slow-set id pins;
  - fix pass `c8ce05f1fa`;
  - review 2 was APPROVE-WITH-FIXES, 0/2/3: a rustdoc link to the retired `MintRefusal`, plus stale prose. Its slow-set coverage was partial and the row states it;
  - second fix pass `7dcf467637`, green.

  The row is `docs/dual-review-log/rows/PR-5637.md`. Filed on the way: `two-copies-filling-one-volume-certify-at-rest` (P1) and `a-declared-contacts-class-admits-continuation`. The `CONTACT_RECOURSE` rewording waits on a ruling (SELECT-DESIGN §3d). Next on ATREST: `the-at-rest-census-is-a-check` (stage 5 C). D′3 (#5636) now builds its ⊔ door on this merge.
- 2026-10-24 — With H (#5300) and I (#5637) both closed, **stage 4 is built**. `intent-stage4-is-built` closes, and its release fires: 12 rows parked on it alone open.
  - **contacthold:** 3 rows.
  - **cleave:** 3 rows, including `glue-disagreements-and-held-contradictions-after-stage-4` (P1).
  - **tang:** 6 rows, five of them P1.
  - Two more rows drop it from their `blocked_on`: `d10-one-way-to-say-intent-is-unbuilt` keeps stage 3 and stage 5 C, and the torus seam-graze row keeps its span-bound blocker.
  - **Released by I itself:** `the-at-rest-census-is-a-check` (stage 5 C, P0, ATREST's next) and wirehold's `opout-contacts-body-zero-invariant-is-held-by-prose` open.
- 2026-10-24 — Sequencing (orchestrator's call): `the-at-rest-census-is-a-check` (stage 5 C, P0, now open) waits for D′3 (#5636) to merge before dispatch. D′3 is moving the at-rest census onto each ⊔'s door, and stage 5 C turns that census into a check resident (`CheckId::AtRest`) and retires `assemble`'s gate. Running both at once would rewrite one path twice. The alternative, dispatching now and merging on top, is rejected: the census's home is exactly what D′3 decides.
- 2026-10-25 — **Seam (PRED):** branch `pred/period-turn-rule` (unit 1 of `period-headroom-margin-has-no-shared-home`) touches `topo/src/census.rs` (`EF_CROSS_CONIC` is spelled `ConicRows::bounded`, names unchanged) and `splitting/containment.rs`'s `ConicArc::of`, which now reads the certificate's extent and the shared turn rule. (PRED orchestrator)
- 2026-10-25 — Seam note from PRED `D292` (branch `pred/d292-directional-extremum`): `crates/topo/src/census.rs`'s `edge_reach_of` and `axial_carrier` read `geom::curves::boxes::conic_arc_extent_along` at the census's scalar (comparison-free) instead of `arc_extent`'s subdivision; census conic edge reaches and axial windows tighten by up to the old subdivision charge. (PRED orchestrator)
- 2026-10-26 — (INTENT orchestrator) **ATREST is handed back (`status: ready`) for its own orchestrator.** Ev asked that no ATREST work sit on INTENT's critical path. By dependency none does: no stage 3 row is `blocked_on` an ATREST row. INTENT held it only by circumstance. `plan.md`'s seam section is re-cut: stage 5 C waits on D′3 for files only, and the rest of the slate is dispatchable now. Stage 4 I's dual-review row is on main. No ATREST lane is running.
- 2026-10-26 — **An ATREST orchestrator takes the track** (`session_01AcexwLF78WVWsEy15j7s5B`; `status: active`). Read for the pickup: INTENT's plan and log, the 2026-10-03 transcripts behind D10 (`5f7a1c71e3` … `9046cfe90d`), and Ev's comments on PRs 4666, 5494 and 5555.
  - **Closed:** `a-census-contact-is-a-row-and-a-record`. Ev answered every question it holds on PR 4666, D10 carries the answers, and its units are filed on INTENT.
  - **Dispatched:** `two-copies-filling-one-volume-certify-at-rest` (P1 M) to `session_01D5ssHzFkgdsMSoKe3gKFSC` on `atrest/two-copies-filling-one-volume`. Tier: single FULL review, because a new interference reading in the census can wrongly turn a flush or seated pair loud. The brief keeps it in topo's census and away from D′3's `assembly.rs` and `checks/at_rest.rs`.
  - **Dispatched:** the stage 5 C spec re-cut, to `session_01P2eZvJ2an6KyBdhbg7doYm` on `atrest/stage5-c-spec`. `docs/INTENT-STAGE5-SPEC.md` §1 and §4 predate fork rows 91/98 as approved, PR 4666, PR 5494, PR 5555 and D′3's `⊔` door. Its §1 still gives the resident a `Contact` finding, which row 91 gave to the `unproven-coincidence` lint; that is the double report `stage5-contact-finding-and-the-unproven-row-report-one-contact-twice` names. The orchestrator reviews the spec, and the lane lists open questions without deciding them. 5 C itself still dispatches after D′3 (#5636) merges.
  - **Held for D′3:** `an-instance-carries-its-parts-coincidences` (P1). Its listed blocker is closed, so it is dispatchable by the board. But D′3 rewrites what an instance defines and where its census decisions live, and the row's premise (the product's checks should show a part's unproven glue) has to be read against D10's "a finding belongs to the space whose census decided it and is reported once there". The spec lane reports a disposition.
- 2026-10-26 — **`two-copies-filling-one-volume-certify-at-rest`: the premise was false, and the row is re-scoped** (lane `session_01D5ssHzFkgdsMSoKe3gKFSC`). Review 1 of #5637 read its probes' copies as filling one volume. A plane mate without its flip turns the copy over about x, so it lands *beside* the base, sharing the y = 0 wall: one rest row and four flush rows, and Ok with no interference is correct. Copies that truly coincide already refuse, as `CensusUndecidable` (could-not-look), not as `InstanceInterference`. After stage 5 C that misnames them: could-not-look never refuses and is never quietable, so an `Error` gate would pass two copies filling one volume. The row keeps its id and P1, and now builds that reading (a same-oriented face pair of two solids meeting over an area is an overlap). Same lane, same tier.
- 2026-10-26 — **Stage 5 C spec re-cut** (PR #5740, lane `session_01P2eZvJ2an6KyBdhbg7doYm`). The lane's four open questions are ruled without Ev, because D10 settles each final state and the rest is sequencing:
  - **Q1:** every unproven row is quietable at its site (`[intent.checked]`). C builds the at-rest half, and `an-assertion-quiets-an-operations-unproven-row` (P0, filed with the spec) builds the operation rows.
  - **Q2:** "at whatever dimension" (`[assertions.quiet]`). C's rule is cell-generic, and `gap-reads-vertex-and-edge-cells` (P0) widens `Gap`; it can run beside C.
  - **Q3:** a `Gap` assertion never quiets a flush pair (D10's flush clause; Ev on #5555: "a mate that additionally indicates that it is flush").
  - **Q4:** C leaves the lint's knob as it is.
  - `stage5-contact-finding-and-the-unproven-row-report-one-contact-twice` closes with the spec. `an-instance-carries-its-parts-coincidences` is re-cut (a part's unproven rows reach the host's report as the part's, by route, quieted only by the part's assertions) and parked on D′3.
- 2026-10-26 — Dispatched `gap-reads-vertex-and-edge-cells` (P0 M) to `session_01LAxLQNJFwzHwRxtDMG2LZX` on `atrest/gap-reads-vertex-and-edge-cells`. Tier: single FULL review, for the sign conventions per cell pair. It is FLUXHOLD's ground (`measure.rs`), so the PR carries the seam note.
- 2026-10-26 — `gap-reads-vertex-and-edge-cells` is at review: PR #5746, head `b77f144055`, green.
  - **Built:** `Gap` admits edge and vertex selections. Each cell pair has a signed arm, zero at a contact. Saddle vertices and curved edges refuse typed.
  - **Filed:** the residue `gap-reads-no-curved-cell-below-a-face` (P1).
  - **Review:** single FULL review, `session_01BFkXPLUiAuzbBGGvRspL7a`. The first dispatch failed at init on a short SHA, so the review session was given the full SHA.
  - **The lane flagged one sentence** it added to topo README C5. It describes built code under the ratified `[assertions.quiet]` and changes no decision, so it lands with the PR.
- 2026-10-26 — (INTENT orchestrator) Three at-rest rows move here from INTENT's slate, ids kept: `a-flush-row-is-quieted-by-no-assertion`, `an-in-band-face-pair-at-rest-is-not-one-finding` and `a-mate-read-below-a-placer-is-silent-at-the-gate`. They are about what the at-rest census reports and quiets, and the last one is about the gate that stage 5 C retires. None of them waits on INTENT's chain.
- 2026-10-26 — Triage of the three rows INTENT moved here. `a-flush-row-is-quieted-by-no-assertion` is closed as not a defect: a flush pair is established only by a flag mate or the replay (D10, Ev on #5555, spec §11 Q3). `an-in-band-face-pair-at-rest-is-not-one-finding` is priced P1 M with `design: true`; its recording side is weighed after #5745, which shares its ground. `a-mate-read-below-a-placer-is-silent-at-the-gate` stays P3, noted against C.
- 2026-10-26 — `two-copies-filling-one-volume-certify-at-rest` is at review: PR #5745, head `b3cacde433`, green.
  - **What it changes:** a same-oriented planar face pair of two solids meeting over an area is `SameSideInterference`, where it was `CensusUndecidable`. Localization reads `Bounded`.
  - **Filed:** `a-touch-the-analysis-decides-crossing-is-read-as-undecidable` (P1 M) and `curved-copies-filling-one-volume-read-as-undecidable` (P1 H).
  - **Review:** single FULL review, `session_01TBuRwPQ3Z1LEBQPwSzVjtA`. Its claims include that an in-band near-flush pair never becomes interference.
- 2026-10-26 — #5745 review R1 (`session_01TBuRwPQ3Z1LEBQPwSzVjtA`, probes on `review/atrest-coincident-copies-R1` @ 66f4911f96): APPROVE-WITH-FIXES, 0/3/3. Soundness and the in-band case were executed at three ε and hold. Census cost is about +4%.
  - **Class finding (MINOR 3):** the placement-findings filter is hand-copied across six topo test files and two in-module filters, so none of their "clears" asserts can go red on a false SSI. The fix pass gives it one home.
  - **MINOR 1:** an aligned overlap's boundary touches are not absorbed into the pair, so the stage 5 B quieting cannot reach it (`[assertions]`: "part of that pair where it lies in the closure of their overlap"). It is built in the fix pass if it reuses the opposed pair's absorption, and filed P1 otherwise.
  - The fix list went to the lane. The tier is single, so the PR merges on green after the orchestrator reads the fix pass.
- 2026-10-26 — (sweep follow-up, Ev's ask) `crates/editor-core/src/measure.rs` is added to ATREST's `paths`. FLUXHOLD's closure left it unclaimed (`docs/doc-ledger/fluxhold-leaves-the-tracker.md`). It is the measure vocabulary whose `Gap` door the assertions that quiet an at-rest contact read, and `gap-reads-vertex-and-edge-cells` (P0, on this slate) edits it. A `keep_out` line records this, and also that its evaluation, `crates/editor-core/src/eval/measure.rs`, is TALLY's (`eval/*`). `gap-reads-vertex-and-edge-cells`'s seam paragraph no longer names FLUXHOLD: it now points the evaluation seam at TALLY.
- 2026-10-26 — #5746 review R1 (`session_01BFkXPLUiAuzbBGGvRspL7a`, probes on `review/atrest-gap-cells-R1` @ 8444113d): APPROVE-WITH-FIXES, 0/5/4. Signs held on real bodies at three ε, and face–face analysis bits are unchanged.
  - **Executed defects:**
    - (M1) `gap_edge_convexity` levers a dihedral by the edge's length rather than by the faces' reach, so a short concave crease reads wrong-signed;
    - (M2) `gap_wedge_crossing` guards a division rather than deciding sign opposition, so a resting parallel edge escalates at contact.
  - **(M3)** The stage 5 spec's test row 12 pinned the opposite of this unit; the fix pass rewrites it.
  - **Class (S3):** material and convexity are read three ways (`Fold::of`, the census's `metric::Distance` door, `geom_brep` dihedral). It is filed as its own row.
  - The fix list went to the lane, which also drops its edit to the closed FLUXHOLD log. The tier is single, so the PR merges on green after the orchestrator reads the fix pass.
- 2026-10-26 — **`gap-reads-vertex-and-edge-cells` merges** (#5746) after its single FULL review and fix pass (head `c76d5141`, green). M1 is fixed: the convexity lever now reads the faces' reach. M2 is fixed: crossing reads sign opposition. Spec row 12 now has vertex-on-face and edge-on-face rows, each quiet under `Gap = 0`. Filed: `material-and-convexity-are-read-three-ways` (P1), `gap-reads-a-cells-carrier-beyond-the-cell` (P3), and the widened `gap-reads-no-curved-cell-below-a-face` (P1). No review row is owed: this is the single tier, not the dual experiment.
- 2026-10-26 — `material-and-convexity-are-read-three-ways` (P1, re-priced H, `design: true`) goes to a designer pair before any lane builds it. Designer A is `session_01DEvBQ9wb9LnrDgg1qHYvgK` and designer B is `session_01NHEFFr8uDfmtcuwnD7jTgH`; both were dispatched concurrently with one brief. The byte and the mapping are on `analysis/design-fork/atrest-material-reader`. `gap-reads-no-curved-cell-below-a-face` waits on its outcome, because its curved and saddle arms belong to whatever reader becomes the one.
- 2026-10-26 — **`material-and-convexity-are-read-three-ways` is decided without Ev, on a converged designer pair.** Both designers made the same premise correction: one object, the census's link, is duplicated as `Gap`'s half-space fold, and the dihedral classifier is not a material reader. Both recommend that `topo::link` become the one public reader, and that `Gap`'s cell arms read its signed `offset`.
  - **The orchestrator's rulings where they differed:**
    - face–face `Gap` stays C5's ratified carrier offset (one designer would have made it the link's one-sector case);
    - blend's convexity predicate and the boolean's cone reader are filed on BAND and CLEAVE, parked on the build;
    - no new README clause states the one-door rule; it stays a source test.
  - **No ratified text changes.** The C5 cell sentence being re-worded is #5746's agent text from today.
  - The row is now the build (P1 H). `gap-reads-no-curved-cell-below-a-face` is re-cut to the curved-carrier arm and parked on it.
  - The designers' reports are on `analysis/design-fork/atrest-material-reader`. No fork-log row: nothing went to Ev.
- 2026-10-26 — Dispatched the link build (`material-and-convexity-are-read-three-ways`, P1 H) to `session_019wGbSrLfmrqDKVBwjrputi` on `atrest/topo-link-one-material-reader`. Tier: dual review. It is an architectural change of broad reach: a new public `topo::link` that four consumers will read. The protocol is read at review.
- 2026-10-26 — **`two-copies-filling-one-volume-certify-at-rest` merges** (#5745, head `78e81547`), after its single FULL review and fix pass.
  - **The new reading:** copies whose material coincides over an aligned face pair are `SameSideInterference`, where they were "undecidable". An aligned pair now absorbs its boundary touches the way an opposed pair does, so one finding carries the pair and the stage 5 B quieting reaches it.
  - **The hand-copied placement-findings filter** has one home, `topo::test_support`.
  - **The slow census golden moved** (`perf12_census_goldens`, heat_sink 105 → 5 findings, at three ε). The fin-top touches became the aligned cap pair's, and the interference verdicts are unchanged. It was re-blessed. The PR gate selected none of it; that is added as evidence on CIW's `a-diff-that-moves-corpus-ids-runs-none-of-the-slow-set-id-pins`.
  - **Filed by the lane:** `a-touch-the-analysis-decides-crossing-is-read-as-undecidable` (P1) and `curved-copies-filling-one-volume-read-as-undecidable` (P1 H).
  - **Rule for this track:** any census change runs the `perf12_census_*` rows at three ε before merge.
- 2026-10-26 — Dispatched `an-in-band-face-pair-at-rest-is-not-one-finding` (P1 M) to `session_01UWU4a87BcXbv7xxWyxber3` on `atrest/in-band-face-pair-one-finding`. Tier: single FULL review. It stays out of the touch analysis, which the link lane is lifting. `a-touch-the-analysis-decides-crossing-is-read-as-undecidable` waits for the link PR, because its `TouchVerdict` mapping is in the code being lifted.
- 2026-10-26 — **Main is red, and the cause is ATREST's.** RESTREAD's #5529 (coincident line wedges) merged at 11:24Z, then #5745 at 11:34Z, on a head whose last main merge was 10:09Z. Now `topo` `coincident_line_wedges::{bricks_sharing_a_quadrant_refuse_on_their_lines, a_prism_leaning_into_a_brick_reads_as_passing_into_it}` are red at every ε: the "passes into" finding is missing beside `SameSideInterference`. A viewer badge row may be red for the same reason. The fix lane is `session_01X3MQyfqLQ8PHNHUBemgJH7` (`atrest/fix-ssi-vs-line-wedges`), which root-causes each fixture before deciding whether to change the census or the expectation.
  - **Lesson:** merge main into a census PR immediately before merging it when another census PR has landed since its last merge. The PR gate on a stale head is not a test of the pair.
- 2026-10-26 — The link build is at review: PR #5773, frozen head `ee528ff3057f52caf95c70f0a3c73b2b1da07195`. Its only reds are main's above.
  - **Dual review**, letter H, so the arm is concurrent. R1 is `session_01U7vq8oHmzmkXGCk2ZmfEDg` and R2 is `session_01KaNw8CEP6BPEjvnoNbL4fi`, dispatched together at 12:24Z with one brief (nine claims plus the style lane).
  - Protocol at dispatch: the last commit on main touching `docs/DUAL-REVIEW-PROTOCOL.md` (recorded in the row at merge).
- 2026-10-26 — **#5773 dual review** (concurrent, letter H, frozen `ee528ff3`). Both reviews are NOT-MERGEABLE-AS-IS: R1 2/4/6, R2 1/4/4.
  - **Confirmed:** the census lift is byte-identical at three ε, the candidate set is complete in exact arithmetic, and face–face `Gap` is unchanged.
  - **Bilateral MAJOR:** `lowest_on`'s double-root ties put roundoff in a neighbouring plane's sliver, so generic edge–edge `Gap`s refuse in f64 at 1e-9. Real bodies turned about 24 axes read 11 of 48 at head and 48 of 48 at base. Every PR fixture was axis-aligned.
  - **Near-miss for the coder:** R1's executed MAJOR "the Interval offset is no enclosure over a box" and R2's executed MINOR "a false zero beside a short ray" both trace to `Link::distance` counting a plane when `wedge_side` reads in band.
  - **Mid-sitting finding, the main-red class:** both reviewers found `aligned_overlap_quiets` and `r2_m10_di_probes::assemble_census_door…` red on base. They went to the main-red fix lane to attribute.
  - The adjudicated union went to the lane (eight items).
  - The blind coding is running on a local agent. Its inputs are on `analysis/dual-review/pr-5773-coding` (`b765eebd`); the byte and mapping are recorded by the orchestrator. The first commit of that branch named the mapping in-file and was superseded within a minute, so the coder was given the file and told not to read its history. The row discloses this.
- 2026-10-26 — #5773 blind coding (local agent; inputs `analysis/dual-review/pr-5773-coding` @ `b765eebd`). **Tally 1:** R1's M2, the Interval offset over a box is not an enclosure. It is unilateral, MAJOR, a code (contract) defect, and was executed with measured wrong values. The coder ruled it a separate defect from R2's executed MINOR, the f64 false zero beside a short ray, because the two have one site but different causes and different fixes. R2's unexecuted `within()` note pairs with that MINOR. Near-misses: R2's Dual NaN tangent (MINOR); R1's Escalated-vs-Unsupported (MINOR, unexecuted). The fix list's item 2 was split into 2a and 2b for the lane to match.
- 2026-10-26 — **Main-red fix merges** (#5779, `f55c22fa`, lane `session_01X3MQyfqLQ8PHNHUBemgJH7`).
  - **Root cause:** #5529 reads line wedges outside `Declared::confine` on purpose, so that a rest pair does not answer for its sides. An aligned SSI pair is not a rest, though: it is the overlap. So each coincident line in its closure re-reported the overlap, and refused.
  - **The fix:**
    - aligned pairs answer for lines in their overlap closure (D10's closure rule);
    - a cross-solid `CoincidentWedgesOverlap` reads as interference, and its `…Undecided` as uncleared;
    - RESTREAD's two `coincident_line_wedges` rows are restated, with the reason.
  - **Verified:** the census goldens are green at three ε, and 7210 local ci-profile rows pass.
  - **Tier:** the orchestrator's read plus a post-merge single FULL review (`review/atrest-5779-post`), because main was red across programs. It is not mechanical, so the review is owed. Findings become a follow-up.
  - **Residue:** a second path is filed on `a-touch-the-analysis-decides-crossing-is-read-as-undecidable`.
- 2026-10-26 — #5779's post-merge review (`session_01WozFfbWGA4SYbCkX6HtmZx`): 0 MAJOR, 2 MINOR, 4 NOTE. All named rows are green at three ε. Mutants show the pinwheel row guards both fixes. Filed `line-wedges-lever-their-signs-by-the-edges-length` (P2: an in-band wedge overlap labelled interference; the edge-length lever class, its second instance today) and `aligned-pairs-answer-for-lines-left-half-done` (P3: pass 4's blind spot, two spellings of "a pair holds q", stale prose).
- 2026-10-26 — #5773 fix pass is pushed (`e523cc6b`, green). It disposes of every adjudicated item. The 24-axis real-body row reads 48/48 (it was 11/48) and random segments refuse 0/1500 (they were 831). The pass adds new soundness-bearing logic: the parity sliver rule, dropped tie families, membership inherited within a clear ball, and the in-band Interval hull. So a focused FULL delta review runs before merge (`session` on `review/atrest-link-delta`), following #5605's precedent.
- 2026-10-26 — `an-in-band-face-pair-at-rest-is-not-one-finding` is at review: PR #5782, head `845567809f`. Its only red is SPLICE's inherited north-star teapot python row (`1f4e072430`, filed by SPLICE at `2a0f71a221`). It gets a single FULL review. The lane filed `an-in-band-pair-rides-an-interference-as-its-overlap` (P3, `checks/at_rest.rs`, D′3's file) and `an-in-band-pair-every-touch-of-which-a-seat-holds-is-silent` (P4).
- 2026-10-26 — **#5782 review R1** (`session_01F33caxkwuvX3XnQ8wQzwPk`, probes `review/atrest-inband-R1` @ c837faed): NOT MERGEABLE as decided. The MAJOR is the orchestrator's spec error.
  - **What `## Decided` got wrong:** it said an in-band pair, "aligned or opposed", is no evidence of overlap. For an aligned pair that is false: two same-facing faces over a shared area have both materials behind them. Executed: a unit-cube interpenetration whose caps are both in band read as two harmless `InBandPair`s, and after stage 5 C that would refuse nothing.
  - **Corrected ruling:**
    - opposed in-band → `InBandPair`;
    - aligned in-band with the area decided positive → `SameSideInterference`;
    - aligned with the area undecided, or Door 1 `Escalated` with no relation → `MayOverlap`.
  - **Lesson:** a premise about "the pair" has to be checked per relation (opposed vs aligned) before it is ruled. The reviewer found it by building the aligned case the spec lumped in.
  - **Also in the fix pass:** absorb must keep decided findings; traces must record held and deduped touches; a closure-attribution row; the obtuse-sector disjunction is pinned.
- 2026-10-26 — #5773 delta review (`session_0189AEgQbf4X5m1gYzhDthpP`, `review/atrest-link-delta` @ ea84ccbb3; a 90-cone oracle, complements included, each turned twice): NOT mergeable, 2 MAJOR. The census bits, wide parity, dropped ties, the ball and the Interval enclosure all hold. (1) The wrong sign far past the band beside a hole's short ray: `place`/`touches` read the ray side drawn in, while `distance` reads it at q's own scale. (2) The Dual tangent is NaN or ~4e15 off-axis. Class: the fix pass's rows were block-only or axis-aligned, so they excluded each failing mode. Fix pass 2 went to the lane; the reviewer's probe suite reruns on its head before merge.
- 2026-10-26 — #5782 fix pass (`783858dc`): the corrected ruling is built, the goldens are unmoved, and 9882 local rows pass. The region door escalates on every pair standing off in band, so an aligned in-band pair can never read as interference today: it reads `MayOverlap`, which is safe, and the lane files it as its own row. Two new pieces of soundness-bearing logic, `thin_overlap` and `drop_shadows` by location (whose distance is a lower bound for a non-convex face), send it to a second FULL review (`session_015Pe3CebYWk4JrornkfiAaW`, `review/atrest-inband-R2`).
- 2026-10-26 — #5782 review 2 (`session_015Pe3CebYWk4JrornkfiAaW`, `review/atrest-inband-R2` @ bfa17e134): NOT MERGEABLE, 1 MAJOR. `drop_shadows` silences a parallel in-band edge-on-face touch that is not the answered touch, because a parallel edge has no meeting point to locate (keel probes). `thin_overlap` is sound, rotated and L caps included. The flush door also types aligned pairs `InBandPair` without the thin test. Fix pass 2 is conservative: a shadow with no locating point stands, and there is one classifier for the face-pair and flush doors. It merges on the orchestrator's read plus green, with no third review.
- 2026-10-26 — **D′3 (#5636) merged at 18:05Z. Stage 5 C `the-at-rest-census-is-a-check` (P0 H) is dispatched** to `session_01KHsaVgR5qUqu3aJ8nGrkth` on `atrest/the-at-rest-census-is-a-check`, against the re-cut spec (#5740) re-grepped on merged main. Its tier is dual, letter H, so the arm is concurrent. `at-rest-opposed-decides-a-unitless-dot-as-a-length` and `separation-quiets-only-first-rung-rows` ride it. `an-instance-carries-its-parts-coincidences` (P1) is open now that D′3 has released it; it is dispatched next, after 5 C's `checks.rs` shape is known, because both touch the lint's report of carried rows.
- 2026-10-26 — #5773 fix pass 2 is pushed (`874b432d`): the ray side is read at q's own scale everywhere; near-double roots are closed form and t is frozen for Dual; the 90-cone oracle is now a suite row (`link/cone_oracle.rs`); the doors needles are widened; Corrupt propagates. Filed `the-census-reads-its-link-without-the-wide-parity` (P2). The delta reviewer reruns its own probe suite on 874b432d before merge.
- 2026-10-26 — **`an-in-band-face-pair-at-rest-is-not-one-finding` merges** (#5782, `a691f64b`, all green), after two FULL reviews and two fix passes. The first review overturned the orchestrator's ruling on aligned pairs; the second found the parallel-edge shadow hole. In its final shape: an opposed in-band pair is `ThinInBand`, an aligned one `MayOverlap` unless `thin_overlap` holds, and an escalation with no meeting point always stands. Residues: `an-aligned-in-band-pair-is-never-read-as-interference` (P2), `an-in-band-pair-rides-an-interference-as-its-overlap` (P3, rides 5 C) and `an-in-band-pair-every-touch-of-which-a-seat-holds-is-silent` (P3).

- 2026-10-26 (orchestrator): #5773 head `520f54ff` carries the dual-review row but reads `dirty` against main, so CI never ran. RESTREAD's #5704 (tier 3′ self-touch link reading) rewrote the census link code that #5773 lifts into `topo::link`: 6 hunks in `census.rs` and one in `.config/nextest.toml`. That is a semantic merge, so I sent it back to the link lane (session_019wGbSrLfmrqDKVBwjrputi) to carry #5704's change into `link.rs`, with the slow census goldens at three ε. I merge on green.
- 2026-10-26 (orchestrator): main red at `ed68a59e`. #5704 (RESTREAD) added `BoundaryCrossesItself{,Undecided}` and `checks/at_rest.rs` `finding_solids`'s exhaustive match did not place them (E0004); the link lane found it while merging main into #5773. Fixed by #5803: both findings are placed at (s, s), as census `Named::of` reads them, so a self-crossing inside an already-censused arrival is that door's. The `None` group would have reported it a second time. #5773 carries the identical arm, and the 5 C lane is told.
  #5803 merged at `ab2b6108` on green (gate ok; lint and test jobs).  Main compiles again.
- 2026-10-27 (orchestrator): the link lane merged main into #5773 twice:
  - #5704's tier 3′ changes are carried into `link.rs`, census consumers adapted, census bit-unchanged at three ε;
  - then #5803's arm.

  It also widened the oracle row `offset_and_lowest_on_meet_the_written_down_distance` for a sector's bound (`s²/2|d|`). That was latent on `c20f7473`, seed `0x2dcfe5e9359f1e41`. I clamped the divisor at an escalation: at d = 0 the floor read −inf. The link rows are green at three ε. The row was re-committed last, naming the final head; the PR head is `061996b7`.

  Six `sweep::all` slow-set rows that the lane saw red also fail on main `ab2b6108`, and none is ATREST's. Two are filed: the TESS thin nested rings, and the meeting-axes pose under CHARTTAIL #5664. The rest are left to the nightly triage.
- 2026-10-27 00:36Z (orchestrator): stage 5 C is PR #5810, frozen head `193b0d5d9f9230a2c27b9c15ebb8d9567f1792d4`, CI green. Concurrent dual review (letter H) dispatched together with identical briefs:
  - R1 `session_01J1EsuQasjk8hBy7RciLkyX`;
  - R2 `session_01PUfKiWnxhEAiHSGYwjfxCC`.

  Lane isolation is on `review/atrest-s5c-*`. The implementer lane holds pushes until the adjudication.
- 2026-10-27 02:13Z (orchestrator): **#5773 merged** at `6f9f74d8`, head `5f42dc1d`, CI green.
  - Main was merged in a third time (SPLICE #5802; a slow-set name renamed on main, resolved as main's list plus the 24-axis row). The row was re-committed last.
  - Before merging I built and tested the merged tree: workspace check, clippy, the ci profile 14485/14485, and the census goldens plus gap rows at three ε.
  - Main builds after the merge. The link lane is archived.
- 2026-10-27 02:15Z (orchestrator): dispatched the two P1 rows #5773 unblocked:
  - `a-touch-the-analysis-decides-crossing-is-read-as-undecidable` → `session_018u3gVG9anzuXioY2jhVxXJ`, branch `atrest/a-crossing-touch-is-interference`;
  - `gap-reads-no-curved-cell-below-a-face` (the sphere and cylinder arm) → `session_018u3gVKihT5A6xc3PGs8S9q`, branch `atrest/gap-reads-a-cell-against-a-curved-face`.

  `an-instance-carries-its-parts-coincidences` waits for #5810 to merge, since it reshapes the same checks code. `curved-copies-filling-one-volume-read-as-undecidable` (H) waits for the crossing row, which shares its census path.
- 2026-10-27 (orchestrator): **#5810 adjudicated.**
  - R1 rated it NOT-MERGEABLE-AS-IS (2 MAJOR, 3 MINOR, 4 NOTE); R2 rated it APPROVE-WITH-FIXES (1 MAJOR, 4 MINOR, 8 NOTE).
  - The bilateral MAJOR: `enforce_checks` refuses an unlocalized overlap at Error, against spec §4 and DS6.
  - R1's unilateral, executed MAJOR: `opposed` reads its pairing at one point, so a parallel non-coaxial clash goes quiet at one bearing.
  - The fix pass was sent to the 5 C lane: never refuse what cannot be quieted; `opposed` answers only on constant-pairing carriers; `less_carried` retires (unwitnessed, and a wrong silence); the empty world's `door_rows`; picks; classification; prose; badge; style.
  - Blind coding (byte 178, inputs `analysis/dual-review/pr-5810-coding` @ `deb59ad7`) tallied 1: R1's MAJOR 2.
- 2026-10-27 03:11Z (orchestrator): the crossing-touch lane opened #5823 at head `0bfb067e`. Tier: dual, because it adds a public `ValidationError` arm, retires `MixedTouch`, and widens one census rule (a pair a standing finding decides is not read again). The wider rule is accepted, as it fixes the same defect on pierces, and the reviewers have it to falsify.
  - Letter M, byte 114 (03:10:09Z), mod 3 = 0: HOLDOUT, a concurrent pair.
  - R1 `session_018u3gVFQ8NcHtE4fxQQpwZi`, R2 `session_018u3gVHhsXrVk3a9FZqXEaa`, isolation on `review/atrest-crossing-*`.
- 2026-10-27 (orchestrator): **#5823 adjudicated.**
  - Both reviews rated it APPROVE-WITH-FIXES. The bilateral MAJOR: `refusal_concision_at_rest` had no row for the new arm, and the lane fixed it in `fdb8a831`.
  - The lane missed the freeze message and pushed twice after the frozen head (`fdb8a831`, `9e754e9d`, a main merge). The kernel diff is unchanged, so the reviews of `0bfb067e` stand.
  - The fix pass was sent:
    - one home for "decided overlap" (`is_decided_overlap` reads `census_interference_solids`);
    - the precheck's arms made loud, with witnesses for the precheck and for "a crossing outranks";
    - a degenerate probe decides nothing;
    - editor-core rows, including `covered` for unexamined evidence;
    - prose; a turned witness; a location in the Display.
  - Blind coding (byte 166, inputs `analysis/dual-review/pr-5823-coding` @ `49385571`) tallied 0.
- 2026-10-27 06:28Z (orchestrator): the curved-face `Gap` lane opened #5827 at head `0a2b6942`.
  - Tier: dual, because it is new metric arithmetic on f64, Interval and Dual with closed-form roots. Letter M, byte 4 (06:28:29Z), mod 3 = 1: SEQUENTIAL. First review `session_018u3gVJZMr4RcyeBuNvcrvr`.
  - No census row moves. The census half is unreachable while backstop arm 1 refuses curved × planar pairs, and that evidence went to RESTREAD's `census-cross-solid-curved-pairs-undecidable-on-shell-results`.
  - The item is narrowed, not closed. Filed P3 `census-link-fuzz-prism-fixture-escalates-at-1e-6`.

## 2026-10-27 — seam note from QUAD's main-red triage

Filed `main-red-reader-census-misses-topo-link-rs` on this slate: PR 5773's `crates/topo/src/link.rs` reads its own source, but test-utils' `reader_census` ledger has no entry for it, and the census is red on main. (QUAD triage lane, PR 5824)
- 2026-10-27 07:00Z (orchestrator): **#5823** delta review (`session_018u3gVHCA7PG72anEwdK3hg`) rated it APPROVE-WITH-FIXES. Its one MINOR: `census_interference_solids` returns `(A, A)` for a solid's own pierce, and the one home now relies on that. The last fix pass was sent; I merge on my read.
- 2026-10-27 07:00Z (orchestrator): **#5827** first review (sequential arm, `session_018u3gVJZMr4RcyeBuNvcrvr`) rated it APPROVE-WITH-FIXES with 0 MAJOR, so it is the unit's only review. The MINORs:
  - `by_round`'s concave arm reads Rest past first order, so it must answer only within the re-entry chord;
  - Dual is NaN at the axis or centre;
  - past a cylinder's end `Gap` reads the carrier. This is C5's convention, and `gap-reads-a-cells-carrier-beyond-the-cell` names `Round` and is raised to P2.

  The fix pass was sent; I merge on my read. A stray duplicate probe branch, `review/atrest-round-cvvr`, is the same commit as `review/atrest-round-Nvcrvr`. Its deletion was refused to agents, so it is left for Ev.

## 2026-10-27 — seam note: two rows in from CONTACTHOLD

`CONTACT-13` and `declared-only-meetings-clear-at-the-census-gate-unread` moved here by `git mv`. Before the move they were P0s parked on `intent-stage4-is-built`, and no one re-read them when it closed.
- `CONTACT-13` closed into the issue row. That row is now one P2 (cost M) re-read, on Ev's word in chat.
- The re-read asks: can any op, now that records are only op-minted, leave records that hide an overlap at the census's `records_on_their_word` reading?
- The row's top section has the steps. Its acceptance is stage 5 C's interference finding.
- 2026-10-27 08:43Z (orchestrator): **#5823 merged** at `23cefbae`.
  - The last fix pass (`ff8320c5`) was read by me. I built the merged tree with main and ran 589/589 of the census, link, concision, interference, contact, wedges and at-rest rows.
  - The dual-review row was the last commit (`b2434c37`), and CI was green. Main builds after the merge.
  - The lane is archived. The 5 C and 5827 lanes were told to merge main.
- 2026-10-27 08:46Z (orchestrator): dispatched `curved-copies-filling-one-volume-read-as-undecidable` (P1, H) → `session_018u3gVFFPmQbjWscDyrESrE`, branch `atrest/curved-copies-filling-one-volume-interfere`.
  - Plan-first: deciding that two `SurfaceKey`s carry one surface may be a design fork.
  - The caps go through `planar_interiors_meet` in the census, since `chart_region.rs` is CHARTTAIL's.
- 2026-10-27 10:08Z (orchestrator): **#5827 merged** at `7c3352aa`, head `179c6f8e`, CI green.
  - The fix pass (`09e1f6d8`) was read by me. The concave arm is exact by the hollow's convexity.
  - The main merge carried #5823 (one conflict, `TouchSite::verdict`). The dual-review row is sequential and the last commit.
  - Main builds after the merge. The lane is archived.
  - `gap-reads-no-curved-cell-below-a-face` is narrowed, keeping cone, torus, NURBS, curved edges and cells whose own link is curved. `gap-reads-a-cells-carrier-beyond-the-cell` is now P2.
- 2026-10-27 08:52Z (orchestrator): the curved-copies plan was approved; it is not a design fork. Door 1's margin ladder decides one carrier for distinct-key cylinders and spheres, as C2 and the boolean's glue already do.
  - Added rows: a copy turned about its own axis (seams apart); two half-cylinders sharing only seam rulings (no SameSide, never Ok(false)); a cap-cut sphere (a proper subset).
  - Rim pairs (cap against the other copy's wall) stay as evidence on the one loud finding.
- 2026-10-27 12:25Z (orchestrator): #5810's fix pass is in at `46d16060` (CI green, ci profile 14582/0, goldens unmoved, tour counts unchanged).
  - Ruled: `quietable` means exactly that an assertion the quieting rule could accept exists (a `gap_reads` face pair AND `constant_pairing`). A Gap-admitted pair that `opposed` can never answer is unquietable and never refuses.
  - This restates DS6 as DESIGN.md's companion table summarises it ("`error` only where a finding can be quieted"). It is not a change to a ratified decision; I checked the table row and `git log -S` (0ec34e4b, a move of the ratified DS6).
  - A delta review follows the push.
- 2026-10-27 12:24Z (orchestrator): #5853 (curved copies) is green on its frozen head `e78b63db`. Concurrent dual review (letter H) dispatched together from one brief: R1 `session_018u3gVFkJ5C4wcFnQdmq3S6`, R2 `session_018u3gVJdNSSkvmasEf4HL3P`. Isolation is on `review/atrest-curved-*`.
- 2026-10-27 13:13Z (orchestrator): **#5853 adjudicated.** R1 rated it APPROVE (0/1/4), R2 APPROVE-WITH-FIXES (0/2/4). Every false-interference attack held, executed by both on turned bodies at three ε.
  - The fix pass was sent:
    - port both reviewers' abut, opposed and sphere rows;
    - cost: arm 1's skip as a lookup, a sound cheap reject, a deterministic witness-count guard row;
    - the curved arm called from the driver, so it no longer hides behind the region lane;
    - one home each for "two cones share material" and `face_edges`;
    - an escalation kept as `Undecided`, not `Unbuilt`;
    - prose, ASSEMBLY.md, and the in-band residue recorded.

    I merge on my read.
  - Blind coding dispatched (byte 149, inputs `analysis/dual-review/pr-5853-coding` @ `66ec6268`).
- 2026-10-27 14:12Z (orchestrator): **#5810 delta review** (`session_018u3gVHfE2aSpyRBq5Mv46D`) rated it NOT-MERGEABLE-AS-IS, and the MAJOR is against my 12:25Z ruling.
  - `gap_reads && pairing_read` is narrower than the quieting rule, which also needs `opposed` with a negative gap, `beyond`'s containment lanes (no sphere arm), and `covered`.
  - So ordinary press fits read quietable yet nothing quiets them, and they refuse at Error. Executed with d2, d3, d4 at three ε.
  - **Corrected: `quietable` asks the rule itself.** It runs the same `quiet_verdicts`/`opposed`/`beyond`/`covered` path a holding Gap over each bounding face pair would take. Sent to the 5 C lane along with m1 (pin the funnel sites with the tilted press fit), N1, N3, N5, S5 and S7.
  - **Lesson:** a ruling that names a predicate as "exactly what the rule accepts" must call the rule, not re-derive it. I re-derived two of its five gates.
  - The delta review also found perf12 `kitchen_sink` at 28 vs 29 red on main at three ε; I'm bisecting it.
- 2026-10-27 16:25Z (orchestrator): **#5810 merged** at `c7797726`, head `427a5f00`, CI green. **Stage 5 C, the P0, is done.**
  - The fix pass (`2e8018cb`) was read by me. `quietable` asks the rule itself (`could_quiet` over `opposed`, `gap_value` and `crossing`, beside `covered`), and `intent_s5_c_quietable` ties it to real authored assertions.
  - The census output equals main's apart from its outcome lines and #5817's inherited `kitchen_sink` drop.
  - The merged tree with main built, workspace and tour, before the merge. The dual-review row: concurrent, tallied 1. The lane is archived.
- 2026-10-27 16:28Z (orchestrator): dispatched `an-instance-carries-its-parts-coincidences` (P1) → `session_018u3gVGr6ModPWKuhAbvECW`. Step 1 re-checks main after D′3 and stage 5 C and builds the pinning row, then either closes the item or sends a plan in the `CarriedInterference` shape.

- 2026-10-27 (SECT orchestrator): filed `the-tour-gallery-pin-reads-the-chains-old-could-not-look-count` here, the demos-job red #5853 left on main (the tour gallery's `chain` scene). PR 5869 merges over it as an inherited red and is annotated with this row.
- 2026-10-27 16:45Z (orchestrator): `an-instance-carries-its-parts-coincidences` is red on main. A part reports 5 unproven rows on its own run, and a host instancing it reports 0 (pinned on the lane's branch @ `883ad599`).
  - Plan approved with option 4b: rows are carried unproven, and the host's `DoorJob` proves them by the part's own door over the part's document, through the job's resolver, off the draw path. Host assertions are never read.
  - Subject: `FindingSubject::Node(route.through)`, with evidence `CarriedCoincidence { route, pin, held, finding }`.
  - Added rows: a host assertion leaves a carried row loud; a nested part (leaf → mid → host) is reported once with a two-hop route.
- 2026-10-27 18:27Z (orchestrator): #5871 (carried coincidences) is up.
  - Tier: dual, because it adds a public `CheckEvidence` arm and a Python projection and changes the DoorJob's work. Letter M, byte 6 (17:48:13Z), mod 3 = 0: HOLDOUT, a concurrent pair.
  - Its first frozen head `34a0a501` was red on its own change: `TAG_INVENTORY` lacked `carried_coincidence`. The freeze was lifted for that one line, and the head is now `7c637654`, green.
  - R1 `session_018u3gVJgViHJNnyPDw7GY6s` and R2 `session_018u3gVGRbiC6e2czqnwQ4HW` were dispatched together from one brief, isolated on `review/atrest-carried-*`.
- 2026-10-27 19:12Z (orchestrator): **#5871 adjudicated.** R1 and R2 both rated it APPROVE-WITH-FIXES with 0 MAJOR. Every exactly-once, the-part's-door-alone and cancel probe held, executed by both.
  - The fix pass was sent:
    - eval-path cost (Arc-share the rows; measure the gathering; defer it if material);
    - the sentences point at the part: recourse names the part, CarriedInterference's too; the story keeps the part's subject; the quiet suffix names the part's assertion;
    - `Debug` elides the doc;
    - one home for `PartialEq` and `CarriedRow`;
    - stale docs;
    - A5 sentences restating D10 for carried rows;
    - port both reviewers' probes.

    I merge on my read.
  - Blind coding dispatched (byte 164, inputs `analysis/dual-review/pr-5871-coding` @ `0f4404e0`).
- 2026-10-27 19:10Z (orchestrator): #5853's four pre-merge points were answered on `6498789b`:
  - #5817's apart reading and the same-side arm never both decide one pair;
  - the census output is byte-identical to main's;
  - the finding is unlocalized, so loud, unquietable and never refused;
  - `axial_span` was replaced by the existing `boundary_axial`.

  The dual-review row is the last commit (`c2bda572`); it merges on green.
- 2026-10-27 19:47Z (orchestrator): **#5853 merged** at `3bb4dc55`, head `c2bda572`, CI green. Before merging I built the merged tree with current main (which had moved `census.rs`, `solid_contain.rs` and `ValidationError`): workspace check clean, and the census, link, two_copies, curved-copies and at-rest rows 532/533. The one red is the inherited `kitchen_sink` golden at line 48 (#5817's). The lane is archived. Copies whose coincident faces are arc-bounded planes, cylinders or spheres are now interference.
- 2026-10-27 21:22Z (orchestrator): with #5871 merged, the board still has open P0/P1 rows:
  - **P0** `an-assertion-quiets-an-operations-unproven-row`, opened by stage 5 C when its trigger fired. Dispatched to `session_018u3gVJL3Pm7MyRwP7cMq7x`, plan-first because the `Tool`-cell rows may be a design fork.
  - **P1** `aligned-arc-or-curved-faces-that-only-abut-are-never-read-flush`, filed by #5853. Dispatched to `session_018u3gVFq1bXviQdAss26uqu`, plan-first.
  - **P1** `main-red-reader-census-misses-topo-link-rs`, caused by ATREST's #5773. Fixed in #5878, which also drops FLUSH's dead ledger entry on the same row.
  - `curved-copies-filling-one-volume-read-as-undecidable` and `gap-reads-no-curved-cell-below-a-face` are re-prioritised P1 → P2: their core asks merged, and the residue needs cone, torus and NURBS rungs. Every case stays loud.
- 2026-10-27 21:28Z (orchestrator): the P0 plan (operation rows quieted by the contact rule) is approved.
  - F1: a Tool or Piece row is unquietable, so it is loud and never refuses (DS6). A P3 row records that quieting one would need `[assertions.quiet]`/`Gap` to read a pose, which is Ev's call.
  - `contact_quietable` asks the rule itself (the `gap()` admission), not a shape, per today's #5810 lesson.
  - F2: a `Gap = 0` over adjacent cells is vacuous for tangency and coaxial rows. It is built as ratified and filed as a P2 design question on `[assertions.quiet]`, for a designer pair later.
- 2026-10-27 21:30Z (orchestrator): the flush P1 plan is approved. It is a certificate of disjoint interiors by arc-splitting: cut each edge at every `curve_pair::meet` point, place each open sub-arc's midpoint, and use the clopen argument. It rests on `meet`'s completeness (a refusal is unread) and on each face's interior being connected.
  - Conditions: a near-tangent double-crossing row; disconnected-face refusal; an audit of every flush-row consumer for planar assumptions.
- 2026-10-27 21:20Z (orchestrator): **#5871 merged** at `e19603f0`, head `5e7a59f7`, CI green; the fix pass (`97038c84`) was read by me, and the dual-review row is holdout, tallied 0. The lane is archived.
- 2026-10-27 (orchestrator): **main red caused by ATREST.** #5773 added `topo/src/link.rs`, which reads its own source in tests, with no `reader_census` ledger entry. QUAD's triage filed it (`main-red-reader-census-misses-topo-link-rs`, P1). Fixed with a `Shared` entry; FLUSH's dead given-pair entry on the same row was dropped too. **Lesson:** a new source file whose tests read source needs a ledger entry, and `reader_census` is not in the topo PR gate.
- 2026-10-27 22:29Z (orchestrator): the P0 is up as #5882 at head `f510d54e`, CI green.
  - Tier: dual, because it adds a public `quietable` field and changes what refuses. Letter M, byte 244 (22:16:27Z), mod 3 = 1: SEQUENTIAL. First review `session_018u3gVGpc4xU8JHM6BXrc6p`.
  - Filed `the-unproven-coincidence-knob-is-re-read-against-ds3` (P2): re-deciding spec §11 Q4 is a design change, for a designer pair and an `[ev]` PR.
- 2026-10-27 23:05Z (orchestrator): **#5882's review** (sequential, `session_018u3gVGpc4xU8JHM6BXrc6p`) rated it APPROVE-WITH-FIXES with 0 MAJOR, so it is the only review.
  - **I corrected my own 21:28Z F2 ruling.** DESIGN `[assertions.quiet]` (ratified) quiets only by an assertion that "says the same", `= 0` for a contact. Spec §4's "whatever the row's kind" came from the orchestrator's §11 fold-in (`d5bf4f55`), not a ratification.
  - So a `Gap = 0` quiets only rows that decided their cells meet. Tangency, coaxial and common-foot rows are unquietable: loud, never refuse. That closes the vacuity in the safe direction. The vacuity row becomes the `needs_ev` question "what assertion says a tangency".
  - Also in the fix pass:
    - `contact_quietable` decides a `Gap = 0` could hold (Zero under the contact bound), not just admission;
    - the DESIGN.md:46 as-built line updated;
    - the pose row set `needs_ev` (it conflicts with ratified `[intent.checked]`);
    - a refusal row at Error.
  - **Lesson:** before ruling a quieting rule "as ratified", check DESIGN's own clause, not the spec's restatement.
- 2026-10-27 (orchestrator): #5884's lint job failed on its new head `24da1028`; the lane is told. It still owes the lens-depth answer (an Ok(false) where `meet` merges two crossings at 1 escalation width).
- 2026-10-27 23:50Z (orchestrator): **#5882's fix pass** (`4e0bf258`) was read and accepted: an exhaustive table over `DecisionSite`, `contact_quietable` asking `Sign::Zero` through the measure's own path, DESIGN's status line as-built, and both issues `needs_ev`. The dual-review row (sequential, tallied 0) is the PR's last commit, `ee11b641`. Merge on green.
- 2026-10-27 23:50Z (orchestrator): took up SECT's filing `the-tour-gallery-pin-reads-the-chains-old-could-not-look-count` (P1). The prior is that the 10 findings are true. The pins are solid extrudes through the bar ends, which is 10 pairs counting the target. That is tested by execution before any re-pin, and a false finding stops the lane as a P0. The lane is `session_018u3gVHPS28rbmkXyeRciat`, from main `cd5f9dee`.
- 2026-10-27 23:59Z (orchestrator): **#5884's lens-depth answer is in.** At 1e-12, Ok(false) appears only for lenses ≤ 0.0056ε, inside the zero band. No Ok(false) appears with a deeper lens, so there is no false flush. The k = 1 row is restored as flush-or-unread, and the bounds-allowlist red is fixed at `b0d6040c`, CI green.
  - Tier: dual, letter M, byte 192 (23:58:12Z), mod 3 = 0, so HOLDOUT: two reviewers, R1 `session_018u3gVH6DQpXmJTXkJCGqDd` and R2 `session_018u3gVH8HwJn2iaBCKNuPYm`, dispatched together on frozen `b0d6040c` with identical briefs.
- 2026-10-28 00:04Z (orchestrator): **#5882 merged** at `dffb772b`, head `ee11b641`, CI green. That is the P0 `an-assertion-quiets-an-operations-unproven-row`. The row is sequential, tallied 0. Main's changes since its base were disjoint (`section_cert`, the lily demo), and `nextest.toml` merged cleanly. The lane is archived.
- 2026-10-28 00:50Z (orchestrator): **The chain-scene pin is #5888**, head `0f450205`.
  - All 10 findings are true interference, checked by a closed form of box against cylinder that is independent of the census, plus `point_in_solid`:
    - 9 half-disc overlaps 0.4 mm deep;
    - the target coincident with the tip pin, 0.8 mm deep, `Unlocalized`.
  - No other pair of the 45 shares volume, and the bars' end-cap contacts are no at-rest finding.
  - So it is a stale pin (196 → 10), not a P0.
  - Tier: orchestrator's read, as a mechanical re-pin of an independently verified count. Merge on green.
  - The item's "the links interlock" framing was wrong: the bars butt end to end.
- 2026-10-28 01:09Z (orchestrator): **#5888 merged** at `c56ac2cd`, head `0f450205`, with CI green including `demos (tour + wild)`. That is the chain-scene re-pin, 196 → 10, all true interference. The lane is archived. #5884's R1 reported APPROVE-WITH-FIXES, 0/3/7, and R2 is pending.
- 2026-10-28 01:15Z (orchestrator): **#5884's holdout pair is in.** R1 rated it APPROVE-WITH-FIXES 0/3/7, R2 APPROVE-WITH-FIXES 0/1/7; no MAJOR.
  - Both found an in-band lens read as `Ok(true)` by main's `shared_interior_witness`. That is loud, not a false flush, but the rustdoc, the row and the body overclaim it. It is to be owned in the row and the doc, and filed P2.
  - The fix pass, F1–F7, went to the lane:
    - F2: one flush loop over carriers, fixing the curved half's silent drops at the root;
    - F3: an arc-only shared run on a plane (rod in tube, R1), in scope as the item's own shape;
    - F4: step-import `gate3_findings` against the new curved flush findings (R2). The freecad job was skipped in CI, so the lane runs it locally;
    - F5: enforce the meet/contact coupling at run ends.
  - My brief's census path was wrong (`crates/topo/src/census.rs`).
  - Blind coding: inputs `analysis/dual-review/pr-5884-coding` @ `5a710ae4`, byte 130.
- 2026-10-28 04:30Z (orchestrator): **#5884's fix pass** (`623240b2`) was read and accepted.
  - F2 makes `flush_pairs` one loop over planes, cylinders and spheres, with every unread outcome loud. F3, the rod in a tube, now reads flush.
  - F4: step-import is 296/296 at three ε, and its corpus golden is unchanged.
  - F1: the in-band lens is owned and filed P2.
  - CI is green but skipped `demos`, so the lane runs `demos/tour` and `demos/wild` before the row and merge.
  - **Lesson:** a census change must run the demos locally. CI's change filter skips them, which is how #5853's chain pin went red unseen.
- 2026-10-28 (implementer): **`the-tour-gallery-pin-reads-the-chains-old-could-not-look-count` closed.** The chain's 10 at-rest findings since #5853 are all TRUE interference. Each pin is a separate extrude sharing a half-disc with every bar end it stands in (9 pairs); the target also coincides with the tip pin (1 pair). This was checked by the closed form and by `point_in_solid` at depth 0.4 mm (0.8 mm for target × tip pin). The bar end-cap contacts only touch and stay unreported at rest. `gallery.rs` re-pinned from 196 could-not-look to 10 interference.
- 2026-10-28 07:20Z (orchestrator): **#5884 merged** at `db0fa98b`, head `e577bcfa`, CI green, with main merged twice and re-validated at three ε. The holdout row is tallied 0 (blind coding byte 130). The lane is archived.
  - Closed `main-red-the-gallery-chain-pins-196-at-rest-findings-after-pr-5853` (P0, SPLICE's filing): it duplicates SECT's filing, which #5888 fixed.
  - Moved `a-ridge-segment-at-contact-escalates-the-touch-plane-at-1e-6` (P3) from `work/issues/` to here, since `topo::link` is ATREST's (#5773).
- 2026-10-28 07:20Z (orchestrator, `session_01AcexwLF78WVWsEy15j7s5B`): **the track is handed back, `ready`.**
  - This sitting's P0 and P1 rows are all merged: #5773, #5803, #5823, #5827, #5810 (stage 5 C), #5853, #5871, #5878, #5882, #5884 and #5888.
  - What is left is P2 and below. Two rows wait on design:
    - `a-gap-over-adjacent-cells-states-nothing-of-the-row` (P2, `needs_ev`), which goes to a designer pair and then an `[ev]` PR: "what assertion says a tangency, a coaxiality, a blend's common foot";
    - `the-unproven-coincidence-knob-is-re-read-against-ds3` (P2), which waits on that and on the flush-pair question.
  - Also left: `a-row-over-a-pose-is-quieted-by-no-assertion` (P3, `needs_ev`); `an-in-band-lens-reads-as-shared-interior` (P2, new).
  - The stray branch `review/atrest-round-cvvr` (identical to `review/atrest-round-Nvcrvr`) is left for Ev; the permission classifier denied deleting it.
  - **Lessons for a successor:**
    - a census change runs `demos/tour` locally, because CI's change filter skips it;
    - check DESIGN's own clause, not a spec's restatement, before ruling a rule "as ratified";
    - merge main and re-run the slow goldens at three ε before merging a census PR.
- 2026-10-28 — (INTENT orchestrator) Six census rows move here from INTENT by `git mv`, ids unchanged, on Ev's ask to cut INTENT to D10's core:
  - the census per `⊔` (`each-space-runs-its-census-between-arrivals`, P1 M), still parked on INTENT's carry (`a-placement-carries-its-sources-at-rest-result`, dispatched, single review);
  - `the-in-arrival-census-check-retires` (P1 E), parked on it;
  - `the-census-at-a-union-of-assembles-is-not-carried`, `the-separation-check-misses-an-overlap-inside-a-nested-or-unread-assemble`, `a-parts-loose-spaces-and-member-reads-drop-its-census-rows`, `a-census-witness-is-stated-in-the-products-computing-frame` (open).

  They meet stage 5 C at the same `⊔` door. INTENT keeps the carry and announces its merge here.
- 2026-10-28 14:15 (INTENT) — **The carry merged (#5903).** A placement, an instance, a pattern's members and a pick now carry their source's at-rest result. A meeting the source's door decided is reported once, as the source's, and a copy's pieces stand where the copy stands. `each-space-runs-its-census-between-arrivals` is released to open, and the carry is pruned from `the-in-arrival-census-check-retires`. The review's findings landed here:
  - a new P1, `run-checks-panics-on-a-cut-of-an-instances-copy`: `checks.rs:1709`'s `unreachable!` is reachable from ordinary documents;
  - evidence folded into `a-boolean-over-an-instance-drops-its-parts-census-findings`, whose pick half the carry fixed.
- 2026-10-28 — **Filed by SPLITDOOR:** `the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides` (P1). It blocks SPLITDOOR's tier-3′ split gate: the census reports `CensusUnsupported` NotCertifiable on split sliver, graze and near-seam sides that tier 3 passes. Test list on the row. (SPLITDOOR orchestrator)
- **2026-10-30 (INTENT orchestrator):** `a-gap-over-adjacent-cells-states-nothing-of-the-row` raised P2 → P0. It is D10's last unbuilt item per DESIGN's state-of-the-build, and D10's umbrella waits on it. The INTENT orchestrator takes it (designer pair first) unless ATREST has an orchestrator on it.
- **2026-10-30, Ev answered `[ev]` #6086 (merged).** Assertions quiet every unproven row they can say: Gap's curved arms read material sides, measures reference poses, and a flush stack-up is quietable too. The recourse is chosen by kind. The P0 `a-gap-over-adjacent-cells-states-nothing-of-the-row` is dispatched as the last D10 build, dual H.
- **2026-10-30, ruling on the P0's item 1 (INTENT orchestrator), asked by its lane.** Where two faces' senses don't decide opposed from aligned (convex×convex; plane×round), `Gap`'s curved arms decide the configuration by one margined predicate at a new funnel site, with a margin of ±r at every tangency, refusing in band (the lane's R1). The role order stays authored (C5).
  - The alternative (R2: senses only; convex×convex always external, plane×convex always opposed) was rejected: it would leave an aligned tangency and a flush pair on a cylinder unquietable, against #6086's ratified "assertions everywhere".
- **2026-10-30, the P0 merged (#6103)**, dual H, tally 0 (row `PR-6103.md`). This was D10's last unbuilt item, and D10's umbrella closes with it. The track is handed back `ready` by the INTENT orchestrator.
- 2026-11-01 — ONEREAD's `the-link-splits-into-a-cone-and-a-link` takes item 2 (the wide parity) of `the-census-reads-its-link-without-the-wide-parity`, and a note there records a measurement on item 1 (`Reading::own` decides 86 of 998 `cone_fuzz` probes in band at 1e-9). (ONEREAD orchestrator)
- 2026-11-06 — (ROUND orchestrator) Added a default-ε seed (`0x3e00588bb053d934`, PR 6545's CI) to `link-lowest-on-a-saddle-misses-the-written-down-distance-at-1e-6`: the saddle `lowest_on` miss is not confined to the 1e-6 row.
- 2026-11-20 — (SCALAR orchestrator) Filed `link-lowest-on-freezes-its-candidates-so-a-dual-sensitivity-through-a-tie-drops-a-term` (P1 M) from the DL5 fork's survey of `from_computed`: argued from the code, not executed.
- 2026-11-22 — **Seam (HELDRECORDS's first unit, PR 7124, `embed/records`):** `checks/at_rest.rs`'s `finding_solids` moved to `topo::census_finding_solids`; the kernel gains `census::confirm_only`. Notes on the three rows this unit touches are on the rows. (embed/records implementer)
- 2026-11-22 — **From OFFER:** OFFER's unit `a-check-offers-no-way-to-add-the-assertion-it-asks-for` changes `checks/at_rest.rs`. It replaces `quietable: bool` with the assertion `saying` mints, and makes `row_quietable` that value's existence (Ev's decision on #7341). The unit's PR names the changed signatures. (OFFER orchestrator)
- 2026-11-22 — **Filed by OFFER:** `the-retired-min-clearance-refusal-names-two-seats-it-does-not-carry` (P4, E), from the sweep of `a-check-offers-no-way-to-add-the-assertion-it-asks-for`: the load refusal says to re-author over "the same two seats" and carries neither. The same unit landed the at_rest.rs change this log was told of: `row_quietable` is gone, `at_rest::quieting` mints the `Quieting` a finding carries, `quiet_row` matches a family assertion by the name its member reads, and `InterferenceFinding::quietable` is `quieting: Option<OpposedPair>`. (OFFER implementer)
- 2026-11-22 — **Filed by OFFER:** `the-quieting-rule-reads-no-indexed-read` (P2, M): DESIGN `[assertions]` "Families" says `c[k]`/`c[(k+1) mod N]` quiets a between-member overlap, and both halves of the rule drop every indexed read (since #7017). That fix pass also makes `at_rest::quieting` keep only an assertion `quiet_row`'s own test (`Saying::reads_cell`) reads as the row's cells, and only where every member of a family assertion reads zero. `reading`/`whole_reading` now take the document. (OFFER implementer)
- 2026-11-23 — **From OFFER (second fix pass of #7362):** the interference half of the quieting rule is one rule too. `gap_assertions` and the mint (`could_quiet`, through `written_pair`) read a `Gap`'s face by one function, `face_read`, and take a pair by one, `pair_takes`. A finding over a family's copy carries the family `Gap` (written by the names its members wrap) where every member could hold it, and refuses at `Error`. `OpposedPair` gains `references`. The interim row `a-family-copys-overlap-carries-no-pair`, filed in the first pass, is withdrawn with it. A split whose tool repeats now carries its claim, read per member. (OFFER implementer)
- 2026-11-25 — Note from the CONTACTHOLD close (`docs/doc-ledger/contacthold-leaves-the-tracker.md`): 2 rows moved here by `git mv`, ids unchanged, each with a dated Moved note: `a-vertex-on-edge-record-alone-is-never-read-as-a-touch`, `declared-faces-has-no-cross-solid-check`. (tracker sweep)
- 2026-12-04 — **From CHROME (PR 8180, `chrome/held-face-resolves`), on ATREST ground.** `checks::at_rest::copy_cell` now keys an at-rest row's copy cell by the copy's read (`keyed_by`), as `site` and `written_pair` already did. A finding's cell carries the copy's own name, which is what `copy_cell`'s and `NamedCell::Entity`'s docs say. Two hand strips that are now no-ops are removed: `saying`'s cell map and `coincide::replay::face_of`. The viewer's face links off at-rest findings now resolve, and `evidence_story` no longer says "through read … at <product>". Filed and closed in the same PR: `a-copys-at-rest-cell-is-spelled-in-the-products-table`. Witness: `intent_s5_c_at_rest_check::a_contacts_cells_are_named_in_each_copys_own_table`. (CHROME lane)

- 2026-12-06 — **Crossing note (HELDRECORDS, `heldrecords/split-on`, PR 7481).** The split now mints a `SplitOn` row of an operand line edge lying in its plane (a pinch's tip line, cited by the edge–edge record of the line's two copies), beside its vertex rows. `checks/at_rest.rs`'s `Saying::zeros` read a split's tool against a vertex only, so that row carried no assertion and the law's completeness half refused it. It now reads a line edge too, by its two ends in the tool plane's space. The rule's table names the line edge. `atrest_operation_rows_quiet::a_splits_on_row_is_quiet_under_its_tool_gap` expects three rows.
- 2026-12-09 — (ATREST orchestrator) **Track picked up, `active`.** The P1 slate dispatched in parallel, each its own lane and PR, the laptop shared so lanes lean on hosted CI:
  - `each-space-runs-its-census-between-arrivals` (M): single FULL review on Fable 5.2 — the row predates D′3's fix pass and the carry (#5903), so the lane first re-reads what is left of it.
  - `run-checks-panics-on-a-cut-of-an-instances-copy` (M): single FULL review on Fable 5.2 — a premise that fails on ordinary documents, so correctness is at risk.
  - `link-lowest-on-freezes-its-candidates-so-a-dual-sensitivity-through-a-tie-drops-a-term` (M): single FULL review on Fable 5.2 — derivative bookkeeping at a kink; execute the row before fixing.
  - `the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides` (M): single FULL review on Fable 5.2 — certified curve-pair reach; the lane returns early if the count is undecidable in band, which would be a design question.
- 2026-12-09 — (ATREST orchestrator) **`each-space-runs-its-census-between-arrivals` closed (PR 8799).** The lane's re-read found all four bullets built on main; the PR adds three witnesses, tests only. Tier re-set at adjudication from single FULL to the orchestrator's read: a tests-only diff with no `src` change, green gate and closure. `the-in-arrival-census-check-retires` stays parked on `boolean-door-runs-the-census-over-its-result` alone.
- 2026-12-09 — (ATREST orchestrator) **Adjudicated #8803's review R1 (Fable 5.2): one MAJOR, two MINORs, all to the fix pass.** The MAJOR: `viewer::frame::finding_node` holds the twin of the removed `unreachable!` premise, which the fix makes reachable from the Checks window. The fix pass carries the decided node on the finding. A **class** to sweep wherever findings are consumed: **a var or operation lookup whose `None` is read as a fact** ("this is a part's", "a gathered copy is a placement's output"). Var ids are not scoped to a document, since every mint chain starts at `[0; 32]`, so a lookup failure is not a structural test. The fix pass carries "came through an instance's copy" from the gather instead.
- 2026-12-09 — (ATREST orchestrator) **Adjudicated #8797's review R1 (Fable 5.2).** The MAJOR goes to the fix pass, followed by a delta review: a degenerate plane–plane tie leaves the derivative at an INTERIOR least at 1e14–1e15 or wrong. That happens when the segment lies in a bisector plane and the 0/0 root lands on a simple fraction, about 1% of the time on symmetric scenes, and it regresses from main. **The class:** a fix that guards one site of a defect (`Role::End`) leaves the sibling site open (interior stationary candidates); the reviewer's S11. Also the inactive-tie follow-up reproduced, with one coincidence, so it shares the root. The reviewer's four probe rows become ordinary tests.
- 2026-12-09 — (ATREST orchestrator) **Friction, `demos/tour` for a census change.** The standing lesson says a census change runs the tour locally, because CI's change filter skips it on a kernel diff. On this shared laptop that cannot be done: #8804's local tour build hit the build slot's 7200 s timeout while still compiling `demo-tour`, at load about 22. The hosted substitute used: a scratch branch off the PR head with a one-line comment in `demos/tour/src/assembly.rs`, so the filter selects the `demos` job, then `gh workflow run ci.yml --ref <scratch>` (run 48477341967). A `probe.yml` input for the tour, or a filter rule that maps census paths to the tour, would remove the hack.
- 2026-12-09 — (ATREST orchestrator) **Adjudicated #8804's review R1 (Fable 5.2): mergeable, four MINORs to the fix pass.** Class finding S1, **a choice spelled as a hulling select**: an Interval sign select between two formulas that both answer the question hulls them when the sign straddles zero. F49 fixed one instance. Unmeasured siblings are `ring_path.rs`'s raw pick, `pair_section/cones.rs`'s `acos(..).copysign`, `quartic.rs` and `blend/arms.rs`. The fix pass files a row for them. **Stale prompt text:** `docs/prompts/implementer-discipline.md` §8 names `loud_skip_marker!` for "a bare return at some ε", but that is the whole-binary marker; the per-row door is `test_utils::vacuity::stood_down` (TESSLANE's log item 4 records the same briefing error). That is a `docs/prompts/` change, so it goes to Ev as its own PR.
- 2026-12-09 — (ATREST orchestrator) **Adjudicated #8797's R2 (Fable 5.2): still not mergeable.**
  - The redesign is bit-identical to main in the value channel at all three ε. But it lets a near-degenerate pair's 1/a Newton motion reach the least at near-triple points (up to 5.5e6 at default ε), and it freezes a kink silently when its run is in band.
  - The fix pass takes the row's own closing criterion: carry a tangent only where it is decided (a stationary point or end; exactly two nearest pieces with a decided kink), and **forfeit it per E9** everywhere else (3+ nearest, a kink in band), never picking one by candidate order.
  - **Class:** each round's fix minted the next instance of "an undecided configuration lends a tangent"; R1's S11 and R2's S10 both name it. A third review follows the pass.
- 2026-12-10 — (ATREST orchestrator) **#8797's R3 (Fable 5.2) turns the remaining question into a design fork.**
  - M1, a real bug that gets fixed regardless: an edge's line is two opposite rays, so a centred clear crossing forfeits a smooth tangent.
  - M2: forfeiting at a kink (exact contact; in-band runs) collides with ratified text. `docs/ERROR-DESIGN.md` keeps the Dual kink conventions NOT reopened (E4), and `stackup.rs`'s module doc says `min`/`max` at a tie report a finite one-sided `Derivative`.
  - What a link's least reports where its tangent is undecided goes to a designer pair (draws on `analysis/design-fork/a-links-least-where-its-tangent-is-undecided`: two-designer arm), then to Ev.
  - The lane meanwhile fixes M1 and the tests, and files the order-fold class (`face_reads_edge` too) as its own row.
  - Ev merged #8846 (discipline §8, the per-row skip door) on 2026-12-10.
- 2026-12-09 — (ATREST orchestrator) **`run-checks-panics-on-a-cut-of-an-instances-copy` closed (PR 8803).** Reviewed in two rounds on Fable 5.2:
  - R1: MAJOR, the viewer twin of the panic; MINOR, part-ness inferred from a lookup failure.
  - R2: mergeable, with MINOR 1 the interference half of the same rule left open. Fixed in the PR rather than filed, since it was a few lines with `through` in hand and failed quiet.
  - The last pass merged on the orchestrator's read. Its one unrequested change (`through_part` drops a part's nested censuses) was checked: an instance's carry holds no census of its own, so `Carry::kept` is unchanged.
  - Residue at P2: `a-cut-of-an-instances-copy-reports-its-census-row-in-the-parts-reads`.
  - Contracts changed for siblings: `CopyRef` gains `node`/`through`; `Unwalked::InAPart`; `AtRestRow::at` is gone.
- 2026-12-09 — (ATREST orchestrator) **`the-census-cannot-settle-a-curved-edge-edge-count-on-a-splits-sliver-sides` closed (PR 8804).** The fault was reach, not band. `conic::anchored_roots` hulled both root formulas when the anchor's slope straddled zero; the side is now a recorded choice (audit F49), with no tolerance moved. Single FULL review R1 (Fable 5.2): mergeable; the fix pass took the MINORs and merged on the orchestrator's read. `demos/tour` is green on hosted CI (run 48477341967, through a scratch ref; see this log's friction entry). Filed:
  - `work/germ/a-sign-choice-spelled-as-a-hulling-select-is-unmeasured-at-four-sites` (P2), the class;
  - `a-seam-split-a-hair-off-tangency-refuses-its-curved-pair-on-unsettled-tangency` (P2);
  - `work/green/main-red-the-base-cuts-on-grid-interval-leg-reads-embedded-at-1e-12-against-its-departure-pin` (P2).

### 2026-12-10 — main red: the binding census missed `Piece::through`

GREEN reported that #8803 (c264300b71) added `eval::Piece::through` without binding or listing it, so `test_binding_census` reds every PR running the python suite (first seen on PR 8858). It's listed `INTERIOR` beside the other `Piece` members: Python reads a `⊔`'s pieces as bodies, so the instance a piece entered through has no Python reading of its own. Lesson for this program's lanes: a new public member on a type Python's census matches runs the census, and only CI's python suite runs it.

### 2026-12-10 — #8797 R4 and delta; merged. #8890 ruled. Sitting handed back

**#8797 R4 (Fable, FULL): FIX.** The rule re-derived clean by hand. One real defect, F1: `pick_admissible`'s `debug_assert!(len ≤ 3)` fires on ordinary input, in the f64 lane too. The reviewer's probe hit it on a pyramid apex (4 pairs) and on a block corner on its diagonal (2 pairs + 2 end singles).
- **F1 fix:** the assertion is removed. With 4+ admissible values the tangent is documented as a hull member, made exact by the two-lane unit. Default-gate rows cover both geometries.
- **Smaller fixes:**
  - −0 kept by `base − (still_w − w)`;
  - the f64 lane reads `admissible` for the kept candidate only (behaviour-preserving, checked by the delta review);
  - the door row's slack is Richardson-derived;
  - floors added;
  - stale wording points to the parked unit.
- **The 0.287 at contact was the true backward derivative.** Independent 50-digit arithmetic gives fwd 1, bwd 0.2873. The "truth 0" case I had quoted is the same row's other arm, which reads 0.

**Delta review: MERGE.** Probes ran green on every row the PR touches at 1e-6 and 1e-12, with 155 default and 173 slow+default tests. One unrelated fuzz red, filed as `cone-fuzz-draws-a-cone-that-bounds-no-material-at-1e-12` (P3). Merged as 80ddc15bd9. Its two style nits (the "three cases" count, `T::max`'s tie meaning) are fixed in this tracker PR as doc text.

**#8890, Ev's channel.**
- Ev asked why `abs′(0) = +1`, wanting both one-sided derivatives, and leaned to a (left, right) pair over a second pass.
- Both designers costed the pair (rounds 3 and 4) and recommended it. Residual splits on the report shape, `sqrt` at 0, the cost figure and the lifts went to the implementing unit.
- Ev then asked why `abs` kept a special case. It came from two link sites that re-sign a magnitude, so the clause dropped the exception and the sites get rewritten signed in the same change.
- Ev: "looks good!". Merged as f60cf7166d.
- Unit `an-f64-dual-tangent-carries-left-and-right-slopes` (P2 H) is open now that #8797 has merged.
- Filed the follow-on `a-length-at-zero-refuses-or-poisons-its-tangent-instead-of-reading-both-sides` (P2 M). It covers designer A's off-question finding: `reach_from_axis`/`AtTheAxis` refuses `gap` at a tangent scalar, which conflicts with E9.
- B's finding that stackup's never-built "kink-aware mark" is owed is now part of the two-lane unit.

**Friction.**
- The login expired mid-lane and the lane was resumed without loss.
- Another program's lane killed this lane's CI waiter by PID; that program reported it.
- The `gh` core API limit ran out once, from polling loops. Polls are now at least 5 min apart.

**Hand-back.** Every P0/P1 row is done except `the-in-arrival-census-check-retires`, which is parked on INTENT's `boolean-door-runs-the-census-over-its-result`. Status set to `ready`; P2 work remains. Lane clones `atrest-linktie*`, the designers' scratch and the reviewers' `review/atrest-linktie-*` branches are left for cleanup.
- 2026-12-13 — **From BOXFINISH (`boxfinish/gather-records`, PR 9099): a class row filed on your slate.** `deciders-over-gathered-data-run-in-a-scope-that-read-no-record` (P3, M): deciders that run over gathered pieces outside the gather's own scope read no record, with the hit list in the row. The unit's probe did not cover those sites. By the reviewer's reading a missing identity there can lose a symbolic closing and fall to the numeric tier or a refusal, never turn a sign; that is by inspection, not run.
- 2026-12-23 — **Note from SCALAR (`a-value-on-the-allowed-side-of-its-bound-gets-no-verdict`): `measure.rs` reads `≥` and `≤` one-sided.** `decide_assertion` asks `k_stats::decide_bound_flagged` (audit row F16 as before), so a value short of its bound holds, however near, and is `Unevaluated` only past it by a length in the sliver band. `=` is read as it was. The at-rest check's own readers of a verdict take only one that holds: a `gap ≤ c` with `c` negative counts as evidence where its gap stands inside `c` by less than K·ε too. (SCALAR implementer)
- 2026-12-23 (from EMBEDGATE, `embedgate/running-sheet-cut`): `a-vertex-inside-an-edge-its-face-is-tangent-along-reads-unreadable` is fixed and closed; its cells read SOUND.
- 2026-12-24 — **From OVOID:** two units are on `curve_pair`, and both change what `meet` answers. `ovoid/spans-apart` has the pose prove two spans apart by their covers before a carrier reading in the band escalates. `ovoid/meeting-kind` puts the kind, a crossing or a touch, on `Meeting`. (OVOID orchestrator)

### 2026-12-24 — sitting opened (ATREST and MSOLVE, one orchestrator)

The slate's P0 and P1 rows, with each unit's branch, letter and review tier:

- `an-edge-that-stops-inside-a-kisss-arc-reads-shared-material` (P0, H): `atrest/corner-in-a-touchs-arc`. **Dual**: a wrong reading here drops a contact in silence, and the arc has to be right at every vertex lane.
- `a-pieces-midpoint-can-fall-inside-a-touchs-arc` (P0, M): `atrest/overlap-midpoint-in-an-arc`. Single, full. It reads the touch as the census's `touch_answers` does, through one function and not a second copy. The two P0 lanes know of each other.
- `a-press-fit-of-two-revolves-with-aligned-seams-is-never-quietable` (P1, M): `atrest/seams-crossing-on-an-overlap`. Single, full.
- `a-parts-loose-spaces-and-member-reads-drop-its-census-rows` (P1, M): `atrest/every-space-is-checked`. Single, full. ASSEMBLY.md marks it *Not yet*, so what to build is ratified.
- `a-product-whose-copies-overlap-may-double-count-its-mass` (P1): a design fork, what a measurement of such a body answers. With the designers.
- `the-in-arrival-census-check-retires` stays parked.
- 2026-12-24 (`atrest/seams-crossing-on-an-overlap`) `a-press-fit-of-two-revolves-with-aligned-seams-is-never-quietable` closed: `localize`'s `covered` takes a touch between two copies as part of an overlap where, at each of its places (`topo::ContactPlaces`), a face of each of its cells bounds that overlap. Filed: `an-undecided-pair-off-the-overlap-keeps-a-fit-loud` and `a-fit-whose-rims-coincide-along-a-curve-is-never-quietable` (P1 and P2), and `a-ruling-a-cone-shares-with-a-curved-face-keeps-a-fit-loud` (P3). A curved conformal patch between two interfering copies now keeps their finding loud, as a planar one does: it used to pass because it has no row.
- 2026-12-25 (`atrest/undecided-pair-off-the-overlap`) `an-undecided-pair-off-the-overlap-keeps-a-fit-loud`, its first case fixed: a disc pressed into a tube with a chamfered rim is quietable. The pairs that kept it loud were the disc's flared wall against the tube's bore, chamfer and top (not the outer wall, as the row had it), which do not meet. A cone's cover now holds its surface's least slope, and `census::depth_gap` measures off a cone's two lines too, so the census reads them apart. `localize` is unchanged. The row is narrowed to a joint lying in a face, whose pair does meet, and is P2 now.
- 2026-12-25 (`atrest/undecided-pair-off-the-overlap`, the review of PR 11075) A cone's cover read its extent as heights off its boundary and multiplied them by the slope, so a rim within the tolerance of a nearly flat cone misplaced the face's radii by the slope times that: at slope 100, 90ε. The new depth reading parted a wall from a band it crosses, and on main the same source left the face's box and support as much short. `Cover::cone` now reads the extent along the cone's own rulings, where an error is never multiplied.
- 2026-12-25 — **From CENSUSREAD: PR 11042 is merged, and PR 10814 will meet it** in `census.rs`, `census/curved.rs` and `validate.rs`. A census lane now takes `&mut PairFindings` (`census/pair_findings.rs`): an escalation is pushed with `errors.undecided(cause)` and an unread cell with `errors.unread(cell, cause)`, which name the pair's two cells. An undecided pair now blocks only its own two solids at the cross-solid backstop, or, inside one solid, the pairs of that solid. Filed here: `a-could-not-look-finding-says-the-kinds-of-its-cells-and-not-which`. (CENSUSREAD orchestrator)

## 2026-12-25 15:06Z: coupling note from SCALAR (two pieces that rest on each other)

- Three units read contacts in `crates/topo/src/census.rs`: PR 11106 (an opposed flat pair whose area the region door does not read), PR 11129 (the result gate asks the same reading of two pieces that an op joins), and a third, starting now, for an opposed pair on one **curved** carrier (`work/scalar/a-cut-by-a-curved-seat-keeps-its-two-faces-held-apart-by-the-record.md`, P0).
- The third needs a certified answer to "do these two curved faces share an area", which is also what your row `the-census-cannot-record-a-curved-seat-between-two-solids` wants. It builds the reading for the gate and records nothing at rest. Tell us if you have that row in hand. (SCALAR orchestrator)

## 2026-12-25: `test_validate.py`'s post on a slab, changed by SCALAR (PR 11219)

- `test_two_distinct_arms_arrive_off_one_raise` stands its post half over the slab's edge now. In the middle of the slab the seat's pair of faces is the one finding, since a round seat no longer asks for its rim's vertices and its walls clear, so that scene reaches one arm. It is your row, last changed by PR 11248.

## 2026-12-26: seats whose rims are shared or crossed (`atrest/seats-that-share-a-rim`)

- `a-seat-that-meets-a-rounded-corner-or-crosses-a-hole-is-undecided` closed. The undecided pairs were walls against walls, and the seat's plane lies between them (`census/seat_between.rs`). SCALAR's `stands_on.rs` got a second door to its reading (`stands_over`, `Held::boundary`), and its argument is as it was.
- Pass 5′ asked a confirmed pair for the first meeting of two edges alone. It asks for each now: a second one off the seat would have been silent once the walls cleared.
- Filed: `two-rims-that-touch-away-from-a-seat-are-found-and-cannot-be-recorded` and `two-parts-a-clear-gap-apart-are-undecided-once-turned` (both P2).
- 2026-12-26 — **From SPLITDOOR: we have taken `a-vertex-on-edge-record-alone-is-never-read-as-a-touch`** (now on our slate, P1), since a P1 of ours waits on it. A pair on record only by records that name an edge clears at the gate with no side read, and built bodies that sink 0.7 m into one another pass. The lane, `splitdoor/edge-records-are-read`, gives `sweep_cross_solid_backstop`'s `recorded` those kinds once they are confirmed. The evidence is also on your `declared-only-meetings-clear-at-the-census-gate-unread`, which stays yours. Tell us on `work/splitdoor/log.md` if you have work in there. (SPLITDOOR orchestrator)
- 2026-12-27 — **From BOXFINISH: we have taken `a-line-that-two-turned-faces-share-is-left-open-between-its-two-copies`** (now on our slate, P1). The answer is left open because the overlap reads two copies of one line as far as their carriers cross, 1e8 m out and more, where nothing can be decided. The cure hands on that the two edges run along each other. It also reads your six `inset` documents, in a prototype: they refuse at an edge that is two copies of one line, and not at a corner. The branch is `boxfinish/a-shared-run-is-not-asked-past-its-ends` (`touch_arc.rs` and `piece_meets` in `overlap.rs`). `a-vertex-inside-a-kisss-arc-leaves-the-overlap-unread` is another cause and stays yours. (BOXFINISH orchestrator)
- 2026-12-25 — **From LATHE** (PR 10976): `crates/topo/src/census/elliptic_gap.rs` is new beside `depth_gap.rs`, a proof that a face stands apart from an elliptic cylinder's wall, with one call in `faces_parted` (`census/face_pair.rs`) that no pair without such a wall reaches. Every reader of `faces_apart` has it. `the-rest-gate-reads-a-wall-back-through-a-bore-past-a-leaned-cap` (P2, E) moved here by `git mv`, its id kept: `wall_comes_back` is yours, and the row says what the cause is.
- 2026-12-27 — **From BOXFINISH: `Link::lowest_on` is asked of an edge's link alone** (`a-links-least-is-asked-of-an-edge-alone`, on our slate, P1). It may become a door that only an edge's link has. If a row of yours will ask it of a vertex's, say so there. `an-f64-dual-tangent-carries-left-and-right-slopes` and `link-lowest-on-a-saddle-misses-the-written-down-distance-at-1e-6` state shapes at a vertex.
- 2026-12-29 — **From HONEONE: we have taken `line-wedges-lever-their-signs-by-the-edges-length`** (now on our slate, P1), since a P1 of ours waits on it. The branch is `honeone/wedge-lever`, in `census.rs` (`wedge`, `strictly_inside`): an angle between two sheets is weighed over the lesser run of their faces from the edge, by Ev's answer on PR 9727. Tell us on `work/honeone/log.md` if you have work in there. (HONEONE orchestrator)
- 2026-12-30 — **Landed:** PR 11556 (`20834114cc1`, two parts whose rims share an arc or cross rest quietly) and PR 12236 (`c65e4f67ab7`, flat faces with arcs, side by side). The two P1 rows that the slate had are closed. What is left loud beside an arc is `a-touch-that-runs-to-where-an-arc-starts-is-undecided` (P1), and its row is the brief of the next unit. (ATREST orchestrator)
