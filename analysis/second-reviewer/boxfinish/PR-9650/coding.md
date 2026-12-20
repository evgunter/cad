# PR-9650: blind coding of A.md against B.md

Inputs read: `A.md`, `B.md`, rules 5-7 of `docs/SECOND-REVIEWER-PROTOCOL.md`, and rules 6-7 of `docs/DUAL-REVIEW-PROTOCOL.md`. For format only, an unrelated unit's coding. Nothing else.
This file records what the reports say. It does not judge whether a finding is correct.

Coding rules used here:
- Each row is one underlying defect. When one labelled finding covers several defects, it is split, and the row says so.
- A row is tallied at the higher of its two severities. The "Agree?" column says whether the two labels match.
- If one report gives a finding a severity label and the other raises it only as a style bullet, the row is BILATERAL (cross-tier). Sev for the style side is written "style", and the labelled side counts as higher.
- B has a `## Claims` section beside its NOTE section, with no severity label. A statement there is coded at NOTE level and written "NOTE (Claims n)". A's NOTE section carries its claim checks, so the two are treated as the same tier.
- Evidence: DEM means DEMONSTRATED, INSP means BY-INSPECTION. When a report gives no label, the column describes the support it states, such as a measurement, a log, a pushed row or a read.
- CONTRADICTED marks a row where the two reports state incompatible facts about the same thing. Both statements are quoted.

## 1. Verdicts and self-labelled counts

| | A | B |
|---|---|---|
| Verdict | APPROVE-WITH-FIXES | APPROVE-WITH-FIXES |
| MAJOR | 0 ("None.") | 0 ("None.") |
| MINOR | 5 (1-5) | 7 (M1-M7) |
| NOTE | 12 (6-17) | 6 (N1-N6), plus 13 unlabelled `## Claims` entries |
| Style bullets | 9 (Q1-Q8 and a fresh-instance check; Q1-Q8 exercised) | 8 (S1-S8; Q1-Q5, Q7, Q8 exercised, Q6 only through M1) |
| Rubric: idiom / tests / doc honesty | 4 / 2 / 3 | 3 / 2 / 3 |
| Spec deviations | Reported: instrumentation not in the diff; lens blade not run at base. Silent: `topo::test_support::spline_chart_side` added and uncalled | Silent: M1 (raw sign test with no band or named predicate) |
| Rows pushed | 9 topo rows (one `#[ignore]`d, red at the head) + 2 sweep rows | 4 topo rows + 2 sweep rows |

## 2. Findings at MAJOR / MINOR / NOTE, de-duplicated

| # | Finding | Raised as | Coding | Sev A | Sev B | A ev. | B ev. | Agree? |
|---|---|---|---|---|---|---|---|---|
| F1 | The `chart_side` doc's "at `f64` the sign is the stored data's, rounding paid" overclaims. The nodes are rounded (`c / w` in `area_terms`, the cuts and the `halves` midpoints), so the enclosure is of a rounded polygon. A exhibits a certified wrong sign (`Ok(Negative)` on a triangle of exact area +1/15106; 1 wrong in 28170 reads). B built no wrong sign ("my search found none in 250 s"). | A MINOR 1; B N1 (also B rubric doc honesty) | BILATERAL. The evidence differs: A has a red witness, B reasons from the code. B's search not finding one is not incompatible with A's witness, so the row is not coded CONTRADICTED. | MINOR | NOTE | DEM (red `#[ignore]`d row, probe) | INSP | No, A higher |
| F2 | The PR's rows never reach the lune term, the halving loop, rings, rational pieces or an `Approx` face. Every face they read is one loop and decides on its first pass. Mutants stay green on all PR rows: lune dropped, lune halved, rings dropped, rings doubled, `Approx` skipped (A also: no halving). | A MINOR 2 (also A rubric tests, A style Q3); B M2 (also B rubric tests, B Claims 9) | BILATERAL. Both say unread-as-disagree turns only the `vrev` row red. A argues that half-lune and ring drop/double are equivalent on honest data. B says halved-lune, rings-dropped and `Approx`-skipped are seen by none of B's rows (A has a row for `Approx`-skipped). | MINOR | MINOR | DEM (mutants) | DEM (mutants) | Yes |
| F3 | `crates/topo/README.md:892-896`: the re-worded ratified sentence ("on an embedded shell whose faces agree so every aimed ray reads one side ...") has no main clause, and one line is over-long or unwrapped. | A MINOR 3; B M3. Split from both. | BILATERAL. Both cite the `[ev]` commit d0fc180f2a and both read the added clause as a re-wording that follows the code. | MINOR | MINOR | INSP | INSP | Yes |
| F4 | The same README passage says the gate "reads each face's sense bit". It does not, because exempt faces exist. | A MINOR 3; B M3. Split from both. | BILATERAL | MINOR | MINOR | INSP | INSP | Yes |
| F5 | The re-wording adds a premise ("whose faces agree") to ratified text, so the PR body should say so. | A MINOR 3. Split. | UNILATERAL-A. B reads the same clause as a re-wording but asks for no disclosure. | MINOR | - | INSP | - | - |
| F6 | The closed row says the remaining unread faces are ones "which that row lists". The carrying (claimed) row lists none: they are only in `CurvedSenseInverted`'s rustdoc (B: and in IMPORTGATE's note). | A MINOR 4; B M6. Split from both. | BILATERAL | MINOR | MINOR | INSP | INSP | Yes |
| F7 | The exemption residue has no file under `work/`. A names the large classes (a loop winding a closed channel, unstored rows, Undecided). B gives a periodic tube bounded by two rims and says the gap has no file once the claimed row closes. | A MINOR 4 (also A style Q6); B M6. Split from both. | BILATERAL | MINOR | MINOR | INSP | INSP | Yes |
| F8 | "Every face kind now has its sense read" (closed row) and `side_reader.rs:758-762`'s "the premise's one gap" overstate: the planar arm has its own unread residue. | A MINOR 4 (last sentence) and A style Q5; B M5 | BILATERAL. The support differs: A cites the open row `work/restfront/check-6-planar-arm-skips-ellipse-and-nurbs-loops.md`, B cites `validate.rs:9207-9212` (an enclosure-only edge at a scalar that does not certify). | MINOR | MINOR | INSP | INSP ("likely") | Yes |
| F9 | The claimed row still cites the dead test name `..._a_flip_is_invisible_below` (body line 19). | A MINOR 5. Split. | UNILATERAL-A | MINOR | - | INSP | - | - |
| F10 | Stale pointers to the row's old RESTFRONT home: `work/meta/m6-carried-items-register.md:25`, `work/verdict/m6-sense-gate-recorded-residuals.md:227`. | A MINOR 5. Split. | UNILATERAL-A. B Claims 13 says the `git mv` kept the id and the GREEN/QUAD renames are right, which is a different matter. | MINOR | - | INSP | - | - |
| F11 | IMPORTGATE's dated note says the row's arc-bounded-cap bullet "is as the row says", but that bullet has been false since ATREST-4/13. | A MINOR 5. Split. | UNILATERAL-A | MINOR | - | INSP | - | - |
| F12 | `CurvedSenseInverted`'s exemption list is not the code's. Both name the missing `SplineTrimGap::Periods`, which `chart_side`'s own `# Errors` lists. B also names `Placeholder`, `NoClosedLift` by an empty lift, and a non-positive weight that is reported as `Chain(NoBox)`. | A NOTE 8; B M4 | BILATERAL (partial: A covers `Periods` only) | NOTE | MINOR | read | INSP | No, B higher |
| F13 | `signed_area_sign` decides the side by a raw `total.lo() > 0.0` / `total.hi() < 0.0` on a chart-unit area, with no named predicate and no band. Both sibling arms use a named, length-metered predicate with Zero exempt. This goes against DESIGN `[verdicts]` and is a SILENT spec deviation, though not shown to refuse an honest body. | B M1 (also B rubric idiom, B style Q6 "only through M1") | UNILATERAL-B. A's rubric states the same fact without raising it ("a raw interval test in chart units where the analytic siblings go through a named metric predicate"), and A style Q4 raises the variant doc's "reuses ... length-metered named decides" as untrue of the spline arm. See section 6. | - | MINOR | - | INSP ("sure of the code, likely as a deviation") | - |
| F14 | The PR body says the two `Approx` faces in `r1_lane0_e2e::the_interval_seam_refuses_at_every_public_door` are "unread by `NoClosedLift`". Both are logged as `Unlifted`. | A NOTE 17; B M7. Split from B. | BILATERAL | NOTE | MINOR | measured (read log) | DEM (measured) | No, B higher |
| F15 | A third unread `Approx` face is missing from the body's list: `offc_r1_probes::a_skinned_base_approx_face_earns_the_germ_pair_refusal` (`Unlifted`). | B M7. Split. | UNILATERAL-B. A reports "8 unread in degraded-fit rows" for `Approx` but does not raise the body's list as incomplete. | - | MINOR | - | DEM (measured) | - |
| F16 | Paying rounding on the sums at `f64` is itself against `[simple.conditioned]`, which says nothing charges rounding at `f64`. | B N1. Split. | UNILATERAL-B | - | NOTE | - | INSP | - |
| F17 | The PR body's "No band and no ε enter, so tightening ε cannot flip a verdict." Both reports say `band` enters (through deciding periods). They disagree on whether the body's sentence is true. | A NOTE 10; B M1 (the sentence) and B style S3 (the band) | BILATERAL (cross-tier: B raises the band's entry only as style S3) and **CONTRADICTED**. A: "is not exact: `band` enters `TrimChart::of` through `ChartPeriods::of` ... ε cannot move a sign, but it can move a face between read and exempt". B M1: "is true and is the criterion the brief names, but it is reported as a property, not as a departure". B S3: "`chart_side` takes `band` and uses it only to decide periods." | NOTE | style | INSP, "Not exhibited" | INSP | No, A higher |
| F18 | "at the finest cut" is loose: an all-segment chain holding zero is Undecided with no cut. | A NOTE 8. Split. | UNILATERAL-A | NOTE | - | read | - | - |
| F19 | The cause is typed and then dropped: `if let Ok(side) = chart_side(..)` (`validate.rs:9352`). "Exempt, with a cause" holds only through the test door, and the dispatch's "refuses, with a cause" does not hold. | B N4 (also B N5) | UNILATERAL-B. A NOTE 8 states the mechanism ("every `Err` ... reaches `if let Ok(..)` and is exempt") as a claim that holds, not as a defect. | - | NOTE | - | INSP | - |
| F20 | Halving is uniform rather than adaptive: every curved piece is halved each round, so a face with N curved pieces gets log2(4096/N) rounds. | A NOTE 12 and A style Q7; B N3 | BILATERAL. Both say no honest face reached the 4096 cap. | NOTE | NOTE | read (with timing measurement) | INSP ("likely") | Yes |
| F21 | The three fast census rows the body describes are in bd731eade1, after the frozen head. At the frozen head, the three subsets main accepted are pinned only by the slow `every_subset...` row. | A NOTE 17. Split. | UNILATERAL-A | NOTE | - | read | - | - |
| F22 | The body says three times that the gate reads "the form the spline flux lane integrates". The lane's sign is a separate f64 shoelace with no enclosure (`trimmed.rs:2487` `polygon_winding`), and the lane refuses any ring on a spline face (`props.rs:6453`), so there is no shared form, and the gate is stricter than the flux it cites. | A NOTE 15 | UNILATERAL-A (see section 6 for a reading that makes it bilateral with B S1) | NOTE | - | INSP (citations) | - | - |
| F23 | The PR's sweep of gates that skip splines misses check 9's off-plane arm, `one_region.rs:82-84` (`Plane \| Nurbs \| Approx => continue`). A: no gate checks that a ring on a spline face is nested or wound against its outer loop. B: the gap is already tracked (`work/restfront/the-region-arm-is-silent-on-spline-faces-and-off-admits-edges.md`), so it is not new. | A NOTE 14 (also A style fresh-instance check); B Claims 8 | BILATERAL. The two are compatible: A does not say the gap is untracked. | NOTE | NOTE (Claims 8) | read by a sub-reader, spot-checked | INSP (pattern read) | Yes |
| F24 | The chart-singularity arm passes silently where `place_on_boundary` errs `Unread` (`validate.rs:9712`), a second skip the PR's list does not name. | A NOTE 14. Split. | UNILATERAL-A | NOTE | - | read by a sub-reader, spot-checked | - | - |
| F25 | `kernel_sidecar_fields_match_live_kernel` is red on five fixtures, not only `cut_cylinder` (also `boss_union`, `loft_prism`, `nonuniform_loft`, `swept_elbow`). Its 24 spline reads all agree, so the arm adds no error. | B Claims 12 | UNILATERAL-B. A did not run this test ("not run"). | - | NOTE (Claims 12) | - | measured (executed) | - |
| F26 | `work/boxfinish/log.md` has no entry headed "2026-12-20 08:30" that the dispatch cites, on the PR head, on `boxfinish/briefs` or on main. | B N5 | UNILATERAL-B | - | NOTE | - | read | - |
| F27 | `topo::test_support::spline_chart_side` on a non-spline face hits `unreachable!`, although its doc promises "else why not, as text". | B N6 | UNILATERAL-B. A style Q7 raises the `unreachable!` in `chart_side` as redundant "where the caller already matched". That is a different point. See section 6. | - | NOTE | - | INSP | - |
| F28 | Stale prose the PR's change left. Both name: `spline_trim.rs`'s module header "Three doors read it" (the new reader is a fourth), and `validate.rs:1575` and `injective.rs:706`, which still say the curved arm is for analytic kinds. A also names `validate.rs:7138` and `work/tesslie/planar-mesher-posture-...md:64`. B also names `README.md:58`'s home row. | A style Q4, Q5; B Claims 10 | BILATERAL (cross-tier: A style, B unlabelled Claims entry coded at NOTE) | style | NOTE (Claims 10) | INSP | INSP | No, B higher |
| F29 | `topo::test_support::spline_chart_side` (`lib.rs:405`) is added and nothing calls it. | A spec deviations ("Silent") | UNILATERAL-A. B N6 discusses the same helper's behaviour but not that nothing calls it. | spec dev (silent) | - | read | - | - |
| F30 | Claim 1 holds: no honest body is refused, and every definite disagreement is a deliberate flip. A: 1264 fast-set reads, 17 disagree; plus slow and topo slices. B: 3,811 reads, 8 disagree, all from `m5_s10`. | A NOTE 6; B Claims 1, 3 (and verdict) | BILATERAL (confirmation) | NOTE | NOTE (Claims) | executed (read log) | executed (read log) | Yes |
| F31 | Claim 3 holds in code: every `Err` of `chart_side` exempts, and none refuses. | A NOTE 8; B Claims 3 | BILATERAL (confirmation; F12, F18 and F19 are its defect rows) | NOTE | NOTE (Claims 3) | read | read | Yes |
| F32 | Claim 2: the lune bound is valid for rational pieces with positive weights (winding at most ceil(n/2)). B adds that it is loose (a quadratic's lune is at most half the box), which is why halving it stays sound. | A NOTE 7; B N2, Claims 2 | BILATERAL (confirmation) | NOTE | NOTE | INSP | INSP | Yes |
| F33 | Claim 4: `LiftedRow.pcurve` is the deck-moved image, so a decided-closed move is read through it. Neither built a face that exercises it. | A NOTE 9; B Claims 4 | BILATERAL (confirmation) | NOTE | NOTE (Claims 4) | INSP | read | Yes |
| F34 | Claim 5: `Approx` reads go through the fit, honest `Approx` walls agree, and a flipped one is refused. | A NOTE 11; B Claims 5 | BILATERAL (confirmation) | NOTE | NOTE (Claims 5) | executed (pushed row) | read + 141 agreeing reads ("likely") | Yes |
| F35 | Claim 6: cost is negligible, and no row moves because of the arm. A: typical ~10 us, max single read 4.0 ms. B: mean 12-14 us, max 199 us. | A NOTE 12; B Claims 6 | BILATERAL (confirmation). The maxima differ over different corpora (see section 6). | NOTE | NOTE (Claims 6) | measured | measured | Yes |
| F36 | Claim 7 reproduced: a wall's flip turns its own creases from `Concave` to `Convex` and no other edge. | A NOTE 13; B Claims 7 | BILATERAL (confirmation; both pushed a row) | NOTE | NOTE (Claims 7) | executed (pushed row) | executed (pushed row) | Yes |
| F37 | Claim 12: the hosted run is on this SHA, and its only red slow row, `a_ray_beside_a_moving_silhouette_edge...`, has the same panic site (`:392`) and is not the arm's doing. The lens blade gives the PR's recorded bits. A: the row is red on the merge base's tree too. B: the row logs zero spline reads at the head; the base tree was not built. | A NOTE 16; B Claims 12 | BILATERAL (confirmation) | NOTE | NOTE (Claims 12) | executed (base run) | executed (read log) | Yes |

How the split labels map:
- A MINOR 3 is split into F3, F4 and F5. B M3 is split into F3 and F4.
- A MINOR 4 is split into F6, F7 and F8. B M6 is split into F6 and F7.
- A MINOR 5 is split into F9, F10 and F11.
- A NOTE 8 is split into F12, F18 and F31. A NOTE 14 is split into F23 and F24 (its "row direction is derived ... covered" sentence is a confirmation with no counterpart, and is not given a row). A NOTE 17 is split into F14 and F21.
- B M7 is split into F14 and F15. B N1 is split into F1 and F16. B M1 gives F13, and its sentence on the body's band claim goes to F17.
- B Claims 9 (mutant results) is folded into F2. B Claims 11 points to style S1. B Claims 13 (tracker rename right, lint passes) is a confirmation with no counterpart, and its M6 reference is F6/F7.

## 3. Style findings

Bilateral:
- A third spelling of a loop's chart-area sign (chords plus a bound per curved piece), nothing tying them. A Q1 names `trimmed.rs:2487` and `quad_lane.rs:1477` (`Turn`). B S1 names `loop_winding.rs` (the declared one home for the planar case) and `trimmed.rs` `polygon_winding`/`lune_area`. This is a partial match on sites (A Q1; B S1).
- The check-4 comment added at `validate.rs:9093-9097` states a measured fact with no row behind it. Both pushed a row that now pins it (A Q2; B S5).
- Summing the rings adds nothing to an honest face's sign. A: it only shrinks the margin. B: an unread ring exempts the whole face (A Q7; B S4, also B Claims 1).
- `m5_s10`'s rows keep names that say "planar cap" while now asserting spline walls (A Q8; B S6).

A-only:
- Q3: `every_subset...` says "and by no other face", but `sense_refused` filters `CurvedSenseInverted` only. (B S7 raises another weakness of the same row, listed below.)
- Q4: the variant doc's unchanged "no new margin: the derived side reuses the flux lanes' already-length-metered named decides" (`validate.rs:1627`) is not true of the spline arm. (Related to F13; see section 6.)
- Q6: the feasibility table and the 4096 cap rest on a measurement nothing re-takes.
- Q7: `unreachable!` in `chart_side` for a non-spline surface where the caller already matched.

B-only:
- S2: the sense reader is placed in `spline_trim.rs`, a module about a point against a trim, because the chain reader is there.
- S7: `every_subset...` runs 30 gate calls on one shape, and cannot fail for any face that is not an iso rectangle.
- S8: `validate.rs:10087` `orientation_refused` now carries spline faces into `region_errors`' skip list. This is harmless today only because that arm skips splines anyway.

Absorbed into section 2, not counted here:
- A Q3 (main text, "finding 2") goes to F2. A Q4 (stale passages at 1575, 7138, `injective.rs:706`, the tesslie row) and A Q5 ("Three doors") go to F28. A Q5 (`side_reader.rs:758`) goes to F8. A Q6 (residue unscheduled) goes to F7. A Q7 (uniform halving) goes to F20. A's fresh-instance check goes to F23.
- B S3 goes to F17.

## 4. Tally

| Level | Bilateral | Unilateral-A | Unilateral-B | Severity agreement |
|---|---|---|---|---|
| MAJOR | 0 | 0 | 0 | - |
| MINOR | 9 (F1, F2, F3, F4, F6, F7, F8, F12, F14) | 4 (F5, F9, F10, F11) | 2 (F13, F15) | 6 of 9 agree (F2, F3, F4, F6, F7, F8). A is higher on 1 (F1), B is higher on 2 (F12, F14). |
| NOTE | 12 (F17, F20, F23, F28, F30-F37) | 4 (F18, F21, F22, F24) | 5 (F16, F19, F25, F26, F27) | 10 of 12 agree. 2 are cross-tier: F17 (A NOTE, B style) and F28 (A style, B NOTE (Claims)). 8 of the 12 are claim confirmations (F30-F37). |
| Spec deviation (no severity) | 0 | 1 (F29, silent) | 0 (B's silent deviation is F13, tallied at MINOR) | - |
| Style | 4 | 4 | 3 | - |

CONTRADICTED: 1 row, F17 (NOTE level, also counted above as bilateral).

Evidence on the MINOR rows: DEM on at least one side for F1, F2, F14 and F15. All others are INSP or a read. F1 is DEM on A's side only.

## 5. Tally candidates

None. Neither report raises a MAJOR, so no row meets rule 6(a) of the dual-review instrument.

## 6. Contradictions and alternative dedup readings

Coded CONTRADICTED:
- **F17.** A says the body's "No band and no ε enter, so tightening ε cannot flip a verdict" "is not exact", because `band` decides periods and so can move a face between read and exempt. B M1 says the same sentence "is true". B's own S3 records that `band` is used to decide periods. So the disagreement is over whether that use counts against the sentence, not over the code fact.

Possible contradictions not coded (the objects are not clearly the same):
- **The flip-convention mutant on the PR's rows.** A: "flip the convention: 9 red" of "the 20 edited/added rows (census 3, m5_s11 1, m5_s10 15, vrev 1)", so 11 stay green. B Claims 9: "flip, all-unread, bit-ignored → every PR row red", and B Claims 1: the flip "turns every honest loft red at its builder". The reports count the PR's rows differently (A 20 edited/added, B "the PR's seven rows"), and the two flip mutants may differ in where they act. Read as the same mutant over the same rows, this would be CONTRADICTED.
- **The PR's row count.** A counts 20 edited/added rows, and B says "seven rows" (B rubric: "seven rows, one face shape"). A's 20 also includes "census 3", while A NOTE 17 says the fast census rows the body describes come after the frozen head. Counting units may differ (edited versus new, or rows that read a spline face).
- **The wrong sign at f64 (F1).** A found 1 wrong sign in 28170 reads and pinned it. B: "a wrong sign not built, my search found none in 250 s". A null search does not contradict a witness.
- **Cost maxima (F35).** A gives a 4.0 ms single read (an `Interval` loft) and B gives a 199 us maximum. They measured different corpora: A the whole sweep fast set, B its own slices.

Alternative dedup readings:
- **F13 as bilateral (cross-tier).** If A's rubric line and A style Q4 (`validate.rs:1627`, "reuses ... length-metered named decides" untrue of the spline arm) count as raising the same defect, F13 becomes BILATERAL, A style against B MINOR. MINOR would then be 10 bilateral and 1 unilateral-B. It is coded unilateral because A raises the doc's statement, not the code's departure from its siblings or the band rule.
- **F22 with B S1.** If "the gate does not share the flux lane's form" is read as the duplication B S1 raises, F22 becomes BILATERAL cross-tier (A NOTE, B style). NOTE unilateral-A would drop to 3.
- **F27 with A style Q7.** Both reports point at the `unreachable!` for a non-spline surface. If they count as one defect, F27 becomes BILATERAL cross-tier (A style, B NOTE).
- **F19 with A NOTE 8.** If A's statement that every `Err` reaches `if let Ok(..)` counts as raising the dropped cause, F19 becomes BILATERAL at NOTE.
- **Fold F5 into F3, F15 into F14, F16 into F1.** Each fold removes one unilateral row (F5 from unilateral-A MINOR, F15 from unilateral-B MINOR, F16 from unilateral-B NOTE) and changes no bilateral count.
- **Split F12 into one row per missing cause.** `Periods` stays bilateral (A NOTE, B MINOR). `Placeholder`, `NoClosedLift` by an empty lift, and the `NoBox` report become three unilateral-B MINOR rows.
- **Split F8 by its support.** A's open planar-arm row and B's `validate.rs:9207-9212` residue may be two different planar gaps. If split, each is unilateral MINOR (one A, one B).
- **B's `## Claims` entries.** If B's unlabelled Claims entries are not counted as findings at all, F25 drops out (B-only, unrated). F23 and F28 become unilateral-A (NOTE and style). The confirmation rows F31 and F33-F37 lose their B side.
