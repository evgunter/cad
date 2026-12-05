# Correspondence coding: PR 8364, frozen head `da2c4afca8`, reviews A and B

Source: `A.md` and `B.md` only. Evidence marks are as each review writes them:
EXEC = the review says DEMONSTRATED / ran a probe, mutant, gate or measurement;
INSP = BY-INSPECTION or argued; unstated = no mark (a bare "sure/likely/unsure"
confidence word is not an evidence mark and is given in brackets). Where one
mark covers a grouped finding, the row says so.

## 1. Verdicts as written

| | Verdict | MAJOR | MINOR | NOTE | Style lines | Rubric (idiom / tests / doc honesty) |
|---|---|---|---|---|---|---|
| A | APPROVE-WITH-FIXES | 2 (M1 gate red, M2 `map_scalar`) | 7 (m1-m7) | 6 bullets (the first holds 4 dispatch corrections) | 9 | 4 / 3 / 3 |
| B | APPROVE-WITH-FIXES | 1 (M1 `map_scalar`) | 6 (MINOR-1..6) | 4 bullets (the third holds 3 brief corrections) | 8 | 3 / 3 / 3 |

**The verdicts do not differ**, and the two must-fix lists are the same two items: the open `map_scalar` door and the red hosted gate. What differs is the label on the gate: A rates it MAJOR (M1); B rates it MINOR-1 while naming it in the verdict line as one of the "two things [that] must change before merge". Both say nothing shipped builds a wrong body. The one rubric difference is idiom (A 4, B 3: B counts the copied open closure door and the hand quarter turns against it).

## 2. Bilateral headline

1. **`UnitVec2::map_scalar` takes any closure, so the list of makers is not closed** (claim 2 "Broken" in both). Within one witness kind the closure's output is stored as is: a length-5 / length-2 / length-0 `UnitVec2<f64>`, and an `Interval` box that holds no unit. Both: `UnitVec3::map_scalar` is the same hole (the precedent copied, to be filed outside the fence); the only caller is test-support `ValidatedSegment::lift` passing `U::from_f64`, so no shipped reach. A M2 MAJOR; B M1 MAJOR; both EXEC by probes from another crate.
2. **The hosted gate is red on the frozen head** (run 47571476612, `gate ok` = failure from `test (app)`, the fast-set time bar on `viewer::all frame_policy::a_mate_refusal_draws_every_copy_it_does_not_reach` at 0.376 s against 0.25 s, 5303 of 5303 tests passing). A M1 MAJOR; B MINOR-1. They give **different causes** for why the gate counts that row as edited (6.1).
3. **The table route of a verb's loop (`Profile::new(.., loop.into())`, public) now stops earlier over a box and no row pins it** (`via cw` narrow: finished on base, refuses at the door on head with `MappedSource`); the constructed route is identical to base in all 30 cells, stage and counts. A m1; B MINOR-3. Both EXEC. With it: the module doc's "Into `Dual` or `Sym` there is no read" is false of the code (A m2; B MINOR-2), and the headline maker row `every_maker_holds_a_unit_over_a_box` cannot see direction and gets easier as the enclosure widens (A m5; B MINOR-5).

## 3. Coding table

### 3a. BILATERAL (17)

| # | Underlying finding | A: where / severity | B: where / severity | Class | Evidence A | Evidence B | Divergence |
|---|---|---|---|---|---|---|---|
| X1 | `UnitVec2::map_scalar(f)` stores what its closure returns; the maker list is not closed. Merged here: the module doc's "No maker takes two numbers on trust" false (A); the body's "a director of length 5 is now unwritable" false and the filed free-standing row repeating it (B, M1 and a MINOR-6 bullet); `UnitVec3::map_scalar` the same hole, file it (both); B's Style line "copied verbatim ... `impl Fn` where `lift::Lift` exists"; no shipped caller (A NOTE dispatch (a); B claim 3, 18) | M2 / MAJOR; claim 2; rubric | M1 / MAJOR; claim 2; Style Q1/Q7; end-to-end; rubric | contract-API | EXEC (`p2_map_scalar_stores_what_its_closure_returns`) | EXEC (probes from `profile`'s tests, incl. `p1b`) | none on severity. B alone shows a 1e-15 stretch at `Interval` stored as a frame by `spun_onto` with `rounding()` (0, 0), and names the sealed `Lift` as the existing answer |
| X2 | The hosted gate is red on the head: `test (app)` fast-set time bar, no test failing | M1 / MAJOR; claim 20 | MINOR-1 / MINOR (named in the verdict as must-change) | gate | EXEC (the job log) | unstated (cites the run and its log; no mark) | **severity: A MAJOR, B MINOR. Cause differs (6.1)** |
| X3 | The table route of a verb's loop stops earlier over a box and is unpinned; public via `From<ClosedLoop> for ProfileLoop` + `Profile::new`. Merged here: A's "no `work/` row holds either"; A's f64 table-route ulp movement (246 dump lines, no point moves) | m1 / MINOR; claims 7, 10a, 11; end-to-end | MINOR-3 / MINOR; claims 7, 9, 10a; end-to-end; rubric | test-gap + contract-API | EXEC | EXEC [likely] | claim 7: A "Held for shipped `src`", B "Partly broken". The lists of moved cells differ (6.6) |
| X4 | `unit_vec2.rs` module doc "Into `Dual` or `Sym` there is no read" is false (code carries `f64 → Dual`, `f64 → Sym<f64>`); a carried pair is not a unit as a form, so "at `Sym` the form is the formula" is false of it; contradicts the body's "Decided in the lane". Merged here: `map_scalar<U: Real>` admits targets no sentence covers (A claim 17; B claim 17, naming `Probe`) | m2 (i), (ii) / MINOR; claims 3, 17 | MINOR-2 / MINOR; claims 3, 17, 19; Style Q5; SILENT list; rubric | doc-claim | group mark "DEMONSTRATED / BY-INSPECTION" (`p3` measured: "numeric Zero (symbolic 0)") | EXEC (`p2`, no debug-assert fires; gram −1.1e-16) | A adds `Interval → Sym<Interval>` carried; B adds `Probe` |
| X5 | `reflected_across` at the format edges: `d·d` overflows and the image is `−u` (a unit, wrong way); underflows and the image is `(inf, inf)`; `normalized` handles both | m3 (part) / MINOR | MINOR-4 / MINOR; claim 1 | code | EXEC (`p1_*`) | EXEC (`p3`) | reach: A "unsure anything reaches them"; B "likely low reach", and adds "not poison as the doc says" |
| X6 | `Arc2::from_chord_radials` does not answer a unit at a chord of 1e160 | m3 (part) / MINOR | claim 1 bullet / no label, under "Held, except MINOR-4" | code | EXEC (`p1_*`) | unstated (a "checked edge", value listed) | A a defect (no prescale; silent zeros typed `UnitVec2`); B reports the edge without calling it one. **The measured values differ (6.3)** |
| X7 | `every_maker_holds_a_unit_over_a_box` cannot see direction and `holds_a_unit` only gets easier as the box widens; each mutant is killed elsewhere, so the contract is pinned but not by this row | m5 / MINOR; claim 12; rubric | MINOR-5 / MINOR; claim 12; Style Q3; rubric | test-gap | EXEC (`mutants.txt`: G widened enclosure green; B, D, E, F, H 0 `geom-core` kills) | EXEC (five mutants green on the row) | A ran the widening mutant, B argues it; A adds `a_lifted_direction_holds_a_unit_vector` green under G and "pinned one crate up" |
| X8 | Open tracker rows now false in a fact this change moved, the three both name: `work/told/profiles-validation-refusals-print-two-margins-exactly.md`, `work/boxfinish/a-constructed-loop-keeps-its-directions-beside-its-segments.md`, `work/ovoid/a-profile-segment-is-an-ellipse-arc.md` | m7 / MINOR; claim 15 | MINOR-6 / MINOR; claim 14; Style Q4; "to file" | doc-claim | INSP [sure] | unstated [sure] (claim 14: "my grep") | B lists three more (B2, B3, and the free-standing row merged in X1) |
| X9 | One quarter turn spelled several ways: `verbs.rs` ×3 by hand beside `UnitVec2::quarter_turn`, `spun_onto`'s `0 − c.y`, `seg::perp`, `sugar::left_normal` | Style [likely a class]; claim 5 | Style Q1 [sure]; claims 5, 16; rubric | code | unstated | unstated | A "four spellings", B "3+"; B notes the signed-zero difference |
| X10 | The witness has no in-plane maker into 3-D: `editor-core`'s `trace::heading_in_body` drops it to a bare vector and re-enters through `UnitVec3::checked`; `mate::reach` squares a radial | End to end / no label; claim 4 ("Held") | Style Q1 [likely]; claims 4 ("Partly, by inspection"), 16 | code / contract-API | unstated | INSP | claim 4 verdict differs; whether `heading_in_body` is new (6.9) |
| X11 | Silent deviation: point 5's "nobody reads the frame afterwards" is not true of the code | Spec deviations SILENT | claim 19; Spec deviations SILENT | doc-claim | unstated | unstated | A: the frame "is still measured and re-squared"; B: `register_placed_carrier_ends` reads it |
| X12 | On base `check_directions` ran on a public non-test path (a verb's loop converted to a table and validated; base kept its directions, head strips them); the kind-mismatch arm / new `debug_assert!` is not input-reachable | claim 8 ("Held") / no label | NOTE (Claim 8); claim 8 ("Held, with the NOTE") | doc-claim | unstated (counts given: `into_loop` kept 2 to 4 per verb on base, 0 on head) | INSP for unreachable; unstated otherwise | same fact, opposite reading: A "the lane's row is accurate"; B "the framing 'guarded only the deleted door' is wrong" (6.8) |
| X13 | `ProfileLoop` still carries a directions slot that the table route no longer uses ("a table carries no directions" held in two places; the public accessor vestigial) | Style [unsure] | claim 19; Spec deviations SILENT; Style Q7 [likely] | code / contract-API | unstated | unstated | **contradiction on whether a `ProfileLoop` can still hold directions (6.2)** |
| X14 | Far pose (claim 10b): the far table validates at f64 and its sweep refuses typed at the door on margin 1.86e-9, where base escalated `segment_direction` on the same number; no wrong body | claim 10b / no label | NOTE (Far pose) | code | unstated (values given) | EXEC | B adds the constructed route's refusal at `EndpointStart` and the stale filed row (B3). Over a box the two differ (6.7) |
| X15 | Brief correction: `from_chord_radials` already took `turn: ArcSweep` on base, so point 1's "becomes a sign type" is not this change | NOTE (dispatch d) | NOTE (brief corrections) | process | unstated | unstated | none |
| X16 | Brief correction: `from-f64-sites.tsv` classes `lift` as `fixture`, not "launders"; six sites, two the witness's crossing | NOTE (dispatch b); claim 13 | NOTE (brief corrections); claim 13 | process | unstated | unstated | B adds: 3 point lifts and 1 doc-comment line |
| X17 | The hosted demos job runs only the tour suite | NOTE (dispatch c) | MINOR-1 bullet | gate | unstated | unstated | A adds: no tour test walks the rocker's or the tilted cut's stops, no committed baseline short of nightly renders. A lists the job as fmt, clippy and the `ci` suite; B "tour suite only" |

### 3b. UNILATERAL, A only (20)

| # | Finding | Where / severity | Class | Evidence |
|---|---|---|---|---|
| A1 | `docs/GUIDE.md` §2.2 writes the table spelling `ProfileLoop<f64> = ... .into()` three times and says "Rust hands `Profile::new` a `Vec<ProfileLoop>`", so the body's "the user-facing surface teaches the constructed door" is half the story | m1 (a) / MINOR; end-to-end | doc-claim | under m1's DEMONSTRATED [sure] |
| A2 | `ValidatedProfile::lift_onto`'s doc still says "an arc's recorded radials normalized there" | m2 (iii) / MINOR | doc-claim | group mark "DEMONSTRATED / BY-INSPECTION" [sure] |
| A3 | `normalized((inf, 1))` is `(NaN, 0)`, not all-NaN | m3 (part) / MINOR | code | EXEC (`p1_*`) |
| A4 | f64 is not unchanged where the body is silent: `arc_fillet::carrier_tangent` re-spelled, last bit differs on 44% of random inputs; "the finding is the omission" | m4 / MINOR; SILENT list | code + doc-claim | INSP "plus the arithmetic" (computed outside the tree) [likely] |
| A5 | `a_far_poses_table_validates_with_its_radials_minted` asserts validation only | m5 (part) / MINOR | test-gap | under m5's DEMONSTRATED (no mutant named for it) |
| A6 | The 1e-12 comparison of verb directions against minted ones is gone with the door | claim 10c / no label | test-gap | unstated |
| A7 | The hit list misses one of its own class in a file it edits: `sweep/src/revolve/tube.rs`, `sin_cos` pair handed to `spun_toward` | m6 / MINOR; claim 16 | code | EXEC as marked (DEMONSTRATED by grep) [sure] |
| A8 | The fixture lift narrowed: `lift_onto::<Sym<Interval>>` / `<Dual<Interval>>` worked on base and now fail the debug assertion; its doc and `validated_map.rs`' "total" do not say so | NOTE; NOTE (dispatch a); SILENT list | contract-API (test-support) | EXEC (`p3_f64_into_sym_interval…`) |
| A9 | `UnitVec2::new` has no caller outside its own test (it carries a recourse-roster entry) | NOTE; rubric | code | unstated |
| A10 | A line's recorded director has no reader outside `profile`, so the README's "the mint is the one place that divides ..." is not true of lines; pre-existing | NOTE | doc-claim | unstated |
| A11 | `turned_by` drifts (1000 turns leave 1.1e-13); covered by `spun_onto`'s re-squaring | NOTE | code | EXEC (measured value) |
| A12 | `rocker.rs`' `ops:` narration still reads "`-> Profile::validate`" | NOTE | doc-claim | unstated |
| A13 | `profile/src/path.rs` test docs: the mechanical rename left "`UnitVec2::from_unit`'s contract" and `Ok(UnitVec2 { unit: (0, 0), ang: 0 })` | Style [sure] | doc-claim | unstated |
| A14 | `seg.rs` `validated_kind`: "refused upstream" where upstream is now a `debug_assert!` | Style [sure] | doc-claim | unstated |
| A15 | `Seg::unit` and `UnitVec2::normalized(s.chord)` divide the same chord twice for one segment | Style [likely] | code | unstated |
| A16 | `reversed()` and `Neg` are one operation with two names; `chord` and `normalized` share a body | Style [unsure] | code | unstated |
| A17 | `map_scalar`'s target check is a run-time branch on two associated constants | Style [likely] | code | unstated |
| A18 | `holds_a_unit` and `gram_sign` copied into `profile/tests/a_lifted_direction_encloses_a_unit.rs` | Style [sure] | code (test code) | unstated |
| A19 | `crates/sweep/tests/r1_mate3_mutations.sh` patches `Dir::reversed`, which is gone | Style [sure] | test-gap | unstated |
| A20 | `reflected_across` takes any nonzero vector where point 1 says "across a unit" | Spec deviations SILENT | contract-API / doc-claim | unstated |

### 3c. UNILATERAL, B only (8)

| # | Finding | Where / severity | Class | Evidence |
|---|---|---|---|---|
| B1 | `each_arc_verbs_slab_over_a_box_reaches_its_pinned_stage` (slow; its file is edited) does not appear in the hosted kernel log; run locally, PASS | MINOR-1 bullet | gate | EXEC (local run) |
| B2 | `work/boxfinish/the-extrude-mints-its-plane-normals-…` cites `Unit2` | MINOR-6 | doc-claim | unstated [sure] |
| B3 | The filed far-pose row (`a-recorded-radial-walked-…-far-poses.md`) is stale: what it calls "unmeasured" is now measured | MINOR-6; NOTE (Far pose) | doc-claim | EXEC for the measurement; unstated for the row |
| B4 | `loft_body` accepts `ProfileLoop` sections, which now always carry no directions | claim 7 bullet / no label | contract-API | unstated |
| B5 | `turned_by` and `chord` have no caller outside tests (makers with no user) | NOTE; Style Q7 [likely] | code | unstated |
| B6 | Nothing says the tier can fold `of_angle` / `normalized` at `Sym` | claim 17 / no label | doc-claim | unstated |
| B7 | `new` at `Interval` refuses a box holding zero, and no sentence says so | claim 17 / no label | doc-claim | EXEC (`p4`) |
| B8 | The profile README re-wording leaves an over-long wrapped line | Style Q2 [unsure] | doc-claim | unstated |

## 4. Counts

| | Bilateral | A only | B only | Total |
|---|---|---|---|---|
| All findings | 17 | 20 | 8 | 45 |
| Rated MAJOR by at least one reviewer | 2 (X1 MAJOR / MAJOR; X2 MAJOR / MINOR) | 0 | 0 | 2 |

## 5. Tally candidates

**None.** A raises two MAJORs and B one. B's is A's M2 (X1). A's other MAJOR (X2, the red gate) is raised by B as MINOR-1, so it is BILATERAL with a severity divergence. Criterion (a) is met by no whole finding.

Nearest misses, and the criterion each fails:

- **X2** (the red hosted gate; A MAJOR, B MINOR): (a) **fails**, B raises it, at MINOR and in its verdict line; (b) **fails or doubtful**, class is gate, not code / test-gap / contract-API; (c) holds, counts once; (d) holds for A (a red CI row, the job log). A's diagnosis of the cause (`scripts/check-fast-set-times.py` `edited_tokens` matching a basename spelled in a string literal) is unilateral in its content, since B gives another cause (6.1), but it is the cause of X2, not a second finding, so (c) fails for it as well.
- **B's `p1b` sub-item inside its MAJOR** (a 1e-15 stretch at `Interval` is stored as a frame by `spun_onto`, `rounding()` reports (0, 0)): unilateral in its detail, code, EXEC. (c) **fails**: it is one more demonstration of X1, which A raises as MAJOR.
- **A7** (`tube.rs` missed by the hit list): unilateral, code, counts once, marked DEMONSTRATED (by grep). (a) **fails**: MINOR.
- **A3** (`normalized((inf, 1))` is `(NaN, 0)`): unilateral, code, EXEC. (a) **fails**: part of a MINOR.
- **A8** (the fixture lift narrowed): unilateral, contract-API, EXEC. (a) **fails**: NOTE.
- **A4** (`carrier_tangent` arithmetic): unilateral, code. (a) **fails**: MINOR; (d) **fails**: BY-INSPECTION plus arithmetic outside the tree.
- **B1** (edited slow row absent from the hosted kernel log): unilateral, EXEC by a local run. (a) **fails**: a bullet of a MINOR; (b) **fails**: gate.
- **B7** (`new` at `Interval` refuses a box holding zero, unsaid): unilateral, EXEC. (a) **fails**: no label; (b) **fails**: doc-claim.

## 6. Contradictions on fact

Explicit:

1. **Why the gate counts `frame_policy.rs` as edited (X2).** A: "The diff does not touch that file"; `edited_tokens` counts a Rust file as edited when its string literals spell the basename of a non-Rust file the diff edits, the diff edits `crates/profile/README.md`, and `crates/viewer/tests/frame_policy.rs` spells `"README.md"`. B: "The gate counts that row as edited because the diff touches `viewer/src/pane/viewport.rs` (one `.get()`)." One observation, two causes; the fix differs with the cause.
2. **Can a `ProfileLoop` still hold directions (X13)?** A (Style): "`ProfileLoop` can still hold them (`as_loop().clone()`)". B (claim 19, claim 7): `ProfileLoop::directions()` "answers all-None for every ProfileLoop a user can hold"; `ProfileLoop` sections "now always carry none".
3. **`from_chord_radials` at 1e160 (X6).** A: "a chord of `1e160` gives radials `(0, −0)`, `(0, 0)` typed `UnitVec2`; `1e-170` gives `NaN`/`inf`". B (claim 1): "At 1e160 and NaN: NaN", and a unit at x = 1e-300. Different measured values for the same input size (B's `x` may not be the chord length, in which case this is only apparent).
4. **Decision counts for `via` over the narrow box, constructed route (claim 11).** A: "`via cw` narrow: symbolic 889, numeric 1130, frozen 5 on both". B: "via narrow: sym 885 / num 1170 / frozen 5". Both say head equals base; the numbers do not agree with each other (possibly two different verbs, or two counters).
5. **Which commit wrote the README sentence (claim 15).** A: "Ev's `[ev]` commit `cbdf8717a5` wrote 'a table's are decided once at validate'". B: "The README sentence came from `eca9909b90` (fork 272's recommendation)". Both conclude "Held", but the provenance bears on whether the text is ratified.

Apparent (may reconcile, but read as opposed):

6. **Which table-route cells moved (X3).** A's sweep (all 15 verbs × narrow/wide × both routes) lists `via cw` narrow, `bulge cw` narrow, `split circle` wide and `onto` wide (`SegmentDirection → LineSpan`). B lists `via cw` narrow, `bulge cw` narrow, `split circle` wide and `radius` wide ("goes back to ArcStartOnCarrier"). `onto` wide is absent from B; `radius` wide is absent from A.
7. **Far pose over a box (X14).** A: "over a box both routes stop at `ArcSpan` on both trees". B: "Point-lifted to Interval, the table refuses in validation (ArcStartOnCarrier)".
8. **Claim 8 and the filed free-standing row (X12, X1).** A: "A free-standing misaimed segment cannot enter a `ValidatedLoop` or a public sweep door; the lane's row is accurate." B: the framing "guarded only the deleted door" is wrong, and the filed free-standing row repeats the false sentence "length is now unwritable". They agree on the base fact (converted tables were checked on base) and read the claim oppositely; A speaks to misaim, B to length.
9. **Is `heading_in_body`'s re-entry new (X10, claim 4)?** A: both re-entries are "as on base" (Held). B: "There are new second spellings", marking only `mate::reach` as pre-existing (Partly).
10. **What the GUIDE teaches (A1).** A: §2.2 writes the table spelling three times. B (claim 9): `validated` is "the natural spelling ... as the GUIDE teaches". Compatible only if the guide teaches both.
11. **Does `spun_onto` correct a non-unit input?** A (NOTE): "`spun_onto` re-squares past rounding (`measured_frame`), which covers" a 1.1e-13 drift. B (M1, `p1b`): at `Interval` a 1e-15 stretch passed to `spun_onto` is stored as `u.x = [1.000000000000001]`. Reconcilable if 1e-15 is within "rounding".
12. **Hosted coverage of the edited slow rows and of the tour.** A (claim 20): `test (kernel)` ran "the edited slow rows" green; B: the slow row whose file is edited "does not appear in the kernel log" (while also reporting "slow-edited 25"). A: "no committed baseline" for the rocker and tilted cut and no tour test walks their stops; B (claim 6): "Hosted goldens (editor-core fast set, tour suite) are green".

Differences that are not contradictions:

- Severity of the gate (X2), and the idiom rubric (A 4, B 3).
- Claim verdict words on shared facts: claim 4 (A Held, B Partly), claim 7 (A Held for shipped `src`, B Partly broken), claim 16 (A Partly on `tube.rs`; B describes the three filed rows and a "fresh class", X9 and X10).
- "Makers with no caller": A names `UnitVec2::new` (A9), B names `turned_by` and `chord` (B5). Disjoint lists; neither says the other's has callers.
- `reflected_across` inputs: A at 1e160 / 1e-170, B at 1e170 / 1e-170; same results.
- Mutants: A ten (eight in claim 12), with `geom-core` + `profile` fast sets; B seven against `geom-core --lib` + `profile --lib`. Both find mutant D killed by 13 `profile` rows. Author's mutants re-run: A "RM1 and RM5", B "M1 and M3".
- The renamed table row red on base: A by its own probe, "not of the row"; B "run" (an `into_loop` probe: 2 of 2 directions kept).
- Slow sets: A ran 618 of 1200 `sweep` slow rows (23 red, all red on base); B ran two. Both find the lofted-cylinder row red on head and base with the filed payload. Neither ran `editor-core`'s slow set.
- Both measure the rocker at 21 faces and volume `17.47606972321156`, identical to base.

## 7. Coding judgements the counts or the tally are sensitive to

1. **X2 decides the tally.** Had B not raised the red gate at all, A's M1 would be unilateral MAJOR and EXEC, and would still turn on criterion (b) (class gate). B raises it as MINOR-1, so it is bilateral under the instrument's last rule.
2. **Folded into X1**: the `UnitVec3` precedent, the false "no maker takes two numbers on trust" / "length 5 is unwritable" sentences, the filed free-standing row, B's `p1b` stretch, B's "copied verbatim" style line, and both reviews' "no shipped caller". Coded apart, the free-standing row would be a 9th B-only (doc-claim).
3. **A's m3 is split three ways** (X5 `reflected_across`, X6 `from_chord_radials`, A3 `normalized` at `inf`): three makers, three code sites. X6 is coded BILATERAL because B reports the 1e160 edge in its per-claim section, though B does not call it a defect; coded A-only, bilateral falls to 16 and A-only rises to 21.
4. **X4 merges** the false crossing-scalars sentence, the carried pair's form, and the undocumented targets of `map_scalar<U: Real>` (one paragraph of one module doc). B6 and B7 (further claim-17 doc gaps) are kept apart as B-only.
5. **X8 holds only the three tracker rows both name**; B's extra rows are B2 and B3. Coded as one finding "stale tracker rows", B-only falls to 6.
6. **X12 and X14 are coded BILATERAL though A gives them no label**: the substance is in A's per-claim section. X15-X17 are corrections to the brief or facts about the gate, not defects of the PR; they are coded because each review lists them.
7. **X13** merges A's "held twice ... which should be the one home" with B's "public accessor is vestigial": one leftover slot on `ProfileLoop`. Coded apart, one more A-only and one more B-only, one fewer bilateral.
8. **A's m1 sub-items**: (a) the GUIDE is coded apart as A1 (doc-claim); (b) and (c) stay in X3.

Not coded: each review's list of what it did not run or read; author-reported deviations each relays; inherited reds; agreements on claims held (5, 9, 13, 14, 18).
