# Blind coding: PR 8408, reports A and B, under DUAL-REVIEW-PROTOCOL rule 6

Inputs read: `A.md`, `B.md`, and rules 5 and 6 of `docs/DUAL-REVIEW-PROTOCOL.md`. The first 40 lines of `PR-9120/blind-coding.md` were read for format only. Nothing else was read; the code was not consulted.

Coding conventions used here:

- A finding is one underlying defect (rule 6c). Where one report spreads a defect over several labels (a MINOR, a claim note and a Style bullet, say), it is one row, carried at the highest severity that report gave it.
- A numbered item that bundles separate defects (A MAJOR 2, MINOR 1, MINOR 6, MINOR 7; B MAJOR 3, MINOR 1) is split into one row per defect, each inheriting the item's severity.
- "In passing" means the other report states the same fact but does not label it a finding; rule 6 codes that BILATERAL.
- Items under a report's "each claim" / "Claims" / "NOTE" heading that assert a defect are findings at severity NOTE.
- Demonstration: EXEC = a red probe, a surviving or red mutant, a red CI row, or a measured value; INSP = by inspection.
- Style bullets are findings at severity "style"; the report's own confidence word (`sure` / `likely` / `unsure`) is quoted.
- Verdicts (rule 5): both reports read NOT-MERGEABLE-AS-IS. The blocking reasons differ. A: red hosted gate, the wholeness search (F2), the unbuilt third distance. B: red hosted gate, the unbuilt third distance, stale rows (F6). B says "I found no soundness defect"; A says "no path found that clears a part that should refuse".
- Rule 6(e), the fair pair, cannot be assessed from the reports alone. Both reports are complete, both give a wall clock (A "about 50 minutes", B "about 2 h 20 min"), and neither reports an interruption.

## 1. Findings table

| # | Finding | In A | In B | Coding | Class | A demo | B demo |
|---|---|---|---|---|---|---|---|
| F1 | Hosted `gate ok` on the frozen head is red while the PR body says the gates are green: payload-rung sweep red on `StrangerPart` (fmt, clippy, rustdoc then skipped); fast-set time bar red on 11 rows; slow set died on a runner shutdown; the earlier all-skipped green is not evidence | MAJOR 1 | MAJOR 1 and "The hosted run" section; Spec deviations | BILATERAL, no divergence. They differ on one fact: A measures the asks as the cause of the slow rows (fin crown 1.41 s vs 0.054 s asks-off); B measures the fin crown at 0.07 s on head and main at opt 1 and did not reproduce opt 0 | code / test cost, plus claim (both label it so) | EXEC (red hosted rows, local repro, head vs asks-off timings) | EXEC (red hosted rows, local repro) |
| F2 | The wholeness search refuses valid faces at `WITNESS_CELLS`: caps with points up to 100 bands clear refuse `Budget{RunCuts 4096}`; the verdict depends on the chart (pole vs seam), is not monotone in depth, and flips with the edge sample count (2 / 8 / 64); the unit's rows sample only the passing depths. Claim 13 falsified | MAJOR 2; claims 6 and 13; Style bullet 1 (`sure`); Spec deviations; rubric | not raised as a defect. Claim 13 reads "Held with a nuance. The 7 samples only order the search. A count reaches a verdict only through WITNESS_CELLS exhaustion, a typed (mislabelled, m1) refusal." B's fix-mints-defect Style bullet names `PLACEMENT_PIECES` and `RUN_CUTS/4`, not `WITNESS_CELLS` | UNILATERAL-A, MAJOR. See judgement call 1: B names the mechanism and reaches the opposite conclusion | code (A's label) | EXEC (probe `review_probe_thin_caps`: measured refusals at seven depths on two charts, trace, `SAMPLES` varied) | n/a |
| F3 | The old-count mutant survives at ε 1e-6: the seam-cap row cannot tell the two counts apart there | MAJOR 2 (one bullet) | in passing, claim 13 | BILATERAL (B in passing); **MAJOR item vs NOTE** | test-gap | EXEC (mutant run at three ε) | EXEC (mutant run at three ε) |
| F4 | `[topology.tiers]` asks three distances; the unit builds two, says "the two asks", lists no deviation, and no `work/` row schedules the third ("the rest of an edge"). The pinch row's "`[topology.tiers]` asks nothing of it either" is false on the head | MAJOR 3; Spec deviations | MAJOR 2; claim 1; Spec deviations. Adds: the unit row cites only the PR 8452 ruling; EMBEDCORNER's log parks a P1 on this ask; the row's P2 band is too low | BILATERAL, no divergence | contract (both label it so) | INSP ("BY-INSPECTION") | INSP ("BY-INSPECTION") |
| F5 | A second shape the part definition lets through with no row: an unshared edge joining two shared vertices that bows into the band | NOTE, claim 1 | NOTE, claim 1 | BILATERAL, no divergence. Both tie it to F4's clause; see judgement call 3 | test-gap / contract | INSP | INSP |
| F6 | Rows this diff adds or edits describe code that is gone: the open P1 curved-edge row (`Strangers::near_from_edge`, `SPLINE_HALVINGS`), the failed-lever row, the note added to `honeone/the-wedge-reach…`, the unit row's last section ("a three-halving grid") | MINOR 7 | MAJOR 3. Adds three more lever rows (carrier-arm P3, rate P2, angle-at-a-vertex P2) and the pinch row's gone names | BILATERAL, **MINOR vs MAJOR** | doc-or-claim-only (B's label "doc/claim") | INSP | EXEC by B's own label ("DEMONSTRATED by grep", zero hits) |
| F7 | The survivor claims are stale: mutants the PR and the filed rows call survivors are red on the head (`reach_inf`, undecided station, one station, wholeness inverted, wholeness skipped); only `L ≥ band` still survives, and it is dead for soundness | MINOR 6; claim 9 | MAJOR 3 (last bullet); claims 5, 6, 7 | BILATERAL, **MINOR vs MAJOR** (B carries it inside M3) | doc-or-claim-only | EXEC (mutants re-run) | EXEC (mutants re-run; B's undecided-station is its own variant) |
| F8 | Twelve of the PR's fourteen red mutants were run at an older head (`59d07fb1bf`) | MINOR 6 | not raised | UNILATERAL-A, MINOR | doc-or-claim-only | INSP | n/a |
| F9 | `embed/near-run-pins` does not exist on origin | MINOR 6 | not raised | UNILATERAL-A, MINOR | doc-or-claim-only | EXEC (looked up) | n/a |
| F10 | The open P1 row `the-near-run-part-ask-reads-an-arc-five-thousand-bands-clear-undecided-…` was measured on `966048e69c` and not re-measured | MINOR 7 | not raised (claim 7: "I did not read all three filed rows in depth") | UNILATERAL-A, MINOR | doc-or-claim-only | INSP | n/a |
| F11 | Three filed rows carry no band (undecided station, reach term, f64 cutter) | MINOR 7 | not raised (B cites two of these rows for F7 only) | UNILATERAL-A, MINOR | doc-or-claim-only | INSP | n/a |
| F12 | `Sliver{near}`'s text ("wholly inside the band, so no refinement can decide it") is printed for any `InBand`, a distance found under ε included | MINOR 1. Adds: `length` is the distance of the two points found, not the least | MINOR 2; claim 4 | BILATERAL, no divergence | doc-or-claim-only (A "doc/contract", B "doc/claim") | INSP | INSP |
| F13 | A wholeness refusal is typed and worded as `Budget{RunCuts 4096}` ("the run to the nearest part … was cut 4096 times") where there is no part, no run and often no spent budget | MINOR 1; Style bullet 1 (`sure`) | MINOR 1; claim 6; Spec deviations. Adds: the cap and split-top rows pin the misnamed refusal as their expected value | BILATERAL, no divergence | contract-API (B's label "API/contract"; A "doc/contract") | INSP | INSP |
| F14 | Fixed counts stop silently and surface under another constant's name: `PLACEMENT_PIECES` falls back to the cell reading and the refusal names `RUN_CUTS`; the boundary and trim brackets stop at `RUN_CUTS/4`; `RUN_CUTS`' "counted per part and face … never a silent stop" is false | NOTE, claim 4 ("the '4096 per part and face' is the cell cuts only"); Style bullet 1 (`sure`) | MINOR 7; MINOR 1 (third bullet); Style fix-mints-defect bullet (`likely`) | BILATERAL, **NOTE/style vs MINOR** | doc-or-claim-only, with a code component | INSP | INSP |
| F15 | A `Budget{RunCuts}` from an ask refuses the pair and skips its walk; only a named sliver is held. A crossing pair whose ask runs out reads refused, not `Crosses`. No row reaches it | MINOR 4; Spec deviations | MINOR 3 | BILATERAL, no divergence | code | INSP ("by inspection") | INSP ("BY-INSPECTION") |
| F16 | The fast set pins no body-level named refusal of this unit: the ten `near_run_bodies` row pairs moved to the slow set, which did not run on hosted | MINOR 2 | MINOR 4. Adds: no body row pins an ask's `Undecided` refusal (`budget_none` reds only wholeness and cap rows); A notes the same in claim 9 | BILATERAL, no divergence | test-gap | INSP (plus the `Budget → None` mutant) | EXEC (`budget_none` mutant) |
| F17 | `.config/nextest.toml`'s stated costs do not match the head (wall's foot 170.6 s against 17.6 stated; six more) | MINOR 3 | not raised. B's M1 faults a different cost claim, the PR body's "fin crown 1.4 s; main 0.15 s" | UNILATERAL-A, MINOR | doc-or-claim-only (A's label "claim") | EXEC (measured) | n/a |
| F18 | The endpoint census cannot see the unit's endpoint reads: raw ladders over `structure_bracket()` in `part_distance.rs:61-63, 135-137`, `carrier.rs:31-33` and `extent.rs`, with no `is_certified()` ask. No wrong value found by either | MINOR 5 | MINOR 6 | BILATERAL, no divergence | test-gap (B's label) | INSP (census run, passes 64/21) | INSP ("BY-INSPECTION"; census run, passes) |
| F19 | `the_controls_are_embedded_whole` builds three of five poses and at ε < 1e-9 `continue`s and `return`s silently, against the rule "a control pose is asserted, never skipped" | NOTE, claim 9 Q3 | MINOR 5; Style bullet (`sure`); Spec deviations | BILATERAL, **NOTE vs MINOR** | test-gap | INSP | INSP |
| F20 | `refuses_at_the_edge` accepts a named sliver, a Departure or any `Budget`, so a walk budget can hide an ask that did not fire | NOTE, claim 9 Q3. Adds: `names_a_part_in_band` asserts the high end only | NOTE, claim 9 Q3 | BILATERAL, no divergence | test-gap | INSP | INSP (notes `held_dropped` still reds them) |
| F21 | Placement's Out and its one-station reading are pinned only by the fixture row (`each_run_of_a_part_is_placed_on_its_own`), which places by a fake point door; no body row pins them | in passing: claims 5 and 9 list `one station` and `every-run-off` as red on the two-run row only, and A's Style bullet on `by_placement` says a fixture row alone checks its premise | NOTE, claims 5 and 9; rubric | BILATERAL (A in passing; A reads the two-run row as sufficient) | test-gap | EXEC (mutants) | EXEC (mutants) |
| F22 | The doubled-floor mutant is red on the unit's floor rows only; no body row pins the floors | in passing, claim 9 ("red (floor row only)") | in passing, claim 9 ("unit rows only, no body row") | BILATERAL (both in passing) | test-gap | EXEC (mutant) | EXEC (mutant) |
| F23 | `parts_beside` drops a null edge whose first end has no point, silently | NOTE, claim 1 | NOTE section (dead outside fixtures) | BILATERAL, no divergence | code (latent) | EXEC (probe `review_probe_seam_null_and_lone`) | INSP |
| F24 | `RunPart::Unread` has no production constructor, so the machinery behind it is row-only; `all_parts`/`trim_parts` filter such edges away | NOTE, claim 10 | NOTE section; claim 10 | BILATERAL, no divergence | code (dead surface) | INSP | INSP |
| F25 | Public with no reader outside `extent.rs`: `NEAR_RUN_START_HALVINGS`, `NearRunState`, `SpanBrackets` | NOTE, claim 10 | NOTE, claim 10 | BILATERAL, no divergence | contract-API (surface) | INSP | INSP |
| F26 | Docs still describe the retired lever: `NearRun`'s docs, and the roles of "stranger" / "shared cell" reversed from the reader. A's sites: `extent.rs:2486, 2327-2332, 2341, 2626`, "the low end never falls" (`2501`), the module doc "comparison-free", about 40 reversed uses, `NearPart`'s doc. B's sites: `NearRun`, `RunFrom`, `RunPart`, `CellBudget::RunCuts` | MINOR 1 (`NearPart`); NOTE, claims 10 and 11 | NOTE, claim 11; rubric | BILATERAL, **MINOR/NOTE vs NOTE** (only A's `NearPart` site is MINOR) | doc-or-claim-only | INSP | INSP |
| F27 | The gauge docs cite the branch name: history in docs | NOTE, claim 11 (`gauge.rs:120,171`, `gauge_rows.rs:896`) | NOTE, claims 7 and 11 | BILATERAL, no divergence | doc-or-claim-only | INSP | INSP |
| F28 | `SELF_INTERSECTION_GAP`'s doc describes a cell pair's separation; `past_the_band` now decides the part and whole asks at it too | NOTE, claim 16 | NOTE, claim 16 ("likely, minor") | BILATERAL, no divergence | doc-or-claim-only | INSP | INSP |
| F29 | Latent: `Chord::of_circle` needs a piece within a half turn, held only by `NEAR_RUN_START_HALVINGS = 2`; `with_near_run_start(0)` would break it and nothing asserts it | NOTE, claim 7 | not raised (F43 is the same door, a different point) | UNILATERAL-A, NOTE | code (latent) | INSP | n/a |
| F30 | `Shared::cell(x)?` in `ask` returns `None` (no asks, no refusal) when no shared cell is named: a silent skip, unreachable today | not raised | NOTE section | UNILATERAL-B, NOTE | code (latent) | n/a | INSP |
| F31 | `review_curved_unions_refuse_departure_…` is red (reads `Embedded`), with the asks off too, so not the unit's | NOTE, claim 14 | not raised (not among B's five base reds) | UNILATERAL-A, NOTE | observational (pre-existing) | EXEC | n/a |
| F32 | Five base reds fail on head and main at identical panic lines (square wall arm, `every_withdrawn_tolerance…`, `the_public_surface_door…`, two `shell_general_door` rows) | not raised | NOTE, claim 8 | UNILATERAL-B, NOTE | observational (pre-existing) | n/a | EXEC |
| F33 | The PR's "trim dropped" mutant does not reproduce as stated: B's definition reds only the controls, not 14 rows | not raised (A's own trim-dropped reds four rows and A does not flag it) | NOTE, claim 9 | UNILATERAL-B, NOTE | doc-or-claim-only | n/a | EXEC (B's own definition of the mutant) |
| F34 | The bracket readers ("least magnitude of an enclosure", `lo`/`hi`) are written several times across `part_distance.rs`, `carrier.rs` and `extent.rs` | Style, `sure` | Style, `sure` | BILATERAL, no divergence | style | INSP | INSP |
| F35 | One concept, a piece's distance to a carrier from below, is spelled five or six ways and maxed together in `piece_of` | Style, `likely` | Style, `likely` | BILATERAL, no divergence | style | INSP | INSP |
| F36 | `NearRun`, a curve-to-curve distance engine, lives in the lever-extent file and the module doc does not cover it | Style, `sure` | Style, `likely` | BILATERAL, no divergence | style | INSP | INSP |
| F37 | `halved` and `cut_halved` are twins | Style, `sure` (inside the `extent.rs` bullet) | Style, `likely` | BILATERAL, no divergence | style | INSP | INSP |
| F38 | `by_placement`'s proof is longer than its code and lives only in prose; nothing but the fixture row varies its premise | Style, `likely` | Style, `likely` | BILATERAL, no divergence | style | INSP | INSP |
| F39 | `rows.rs:987` `read_pair_whole` is an alias of `read_pair` | Style, `sure` | Style, `sure` | BILATERAL, no divergence | style | INSP | INSP |
| F40 | Two spellings of "seam": `near_run.rs:56` against `injective.rs` `seam()` | Style, `unsure` | not raised | UNILATERAL-A, style | style | INSP | n/a |
| F41 | `clearance.rs` `FaceRead` / `Regions`: a closure-typed reader with three ask arms and fallbacks on arms that cannot happen; a trait would say so | Style, `unsure` | not raised | UNILATERAL-A, style | style | INSP | n/a |
| F42 | Census, tour and survivor table are measurements quoted in the PR body with no guard on this head | Style, `likely` | not raised | UNILATERAL-A, style | style (claim) | INSP | n/a |
| F43 | `with_near_run_start`: a thread-local test door kept to pin a structure constant | not raised (F29 is the same door, a different point) | Style, `unsure` | UNILATERAL-B, style | style | n/a | INSP |
| F44 | `rows.rs:904` `probe_the_fixtures`, `#[ignore = "a measurement that asserts nothing"]`: a probe left in the suite | not raised | Style, `sure` | UNILATERAL-B, style | style | n/a | INSP |
| F45 | `part_distance.rs:1221` `let _ = lo_signed;` in a test: a dead line | not raised | Style, `sure` | UNILATERAL-B, style | style | n/a | INSP |
| F46 | `shell.rs:882` carries a second Sliver text, not updated for `near` | not raised | Style, `unsure` | UNILATERAL-B, style | style | n/a | INSP |

## 2. Counts

- Distinct findings: **46**.
- BILATERAL: **28**.
  - Same severity on both sides, 22: MAJOR/MAJOR 2 (F1, F4); MINOR/MINOR 5 (F12, F13, F15, F16, F18); NOTE/NOTE 9 (F5, F20, F21, F22, F23, F24, F25, F27, F28); style/style 6 (F34 to F39).
  - Severity divergence, 6: F3 (A MAJOR item, B NOTE in passing); F6 (A MINOR, B MAJOR); F7 (A MINOR, B MAJOR); F14 (A NOTE/style, B MINOR); F19 (A NOTE, B MINOR); F26 (A MINOR/NOTE, B NOTE).
  - Stated in passing by one side: F3 (B), F21 (A). By both: F22.
- UNILATERAL-A: **11**. MAJOR 1 (F2); MINOR 5 (F8, F9, F10, F11, F17); NOTE 2 (F29, F31); style 3 (F40, F41, F42).
- UNILATERAL-B: **7**. MAJOR 0; MINOR 0; NOTE 3 (F30, F32, F33); style 4 (F43, F44, F45, F46).

## 3. Rule-6 tally

Candidates are every finding raised as MAJOR by either side.

| Finding | Raised MAJOR by | (a) unilateral and MAJOR | (b) class code / test-gap / contract-API | (c) dedup | (d) demonstrated by execution | (e) fair pair | Tallied |
|---|---|---|---|---|---|---|---|
| F1 gate red | A and B | no, bilateral | yes (code / test cost; the claim part is excluded) | once | yes, both | not assessable from the reports | no |
| F2 wholeness refuses valid faces | A | yes, on the primary coding (judgement call 1) | yes, code | once (F3 and F13 are separate defects and bilateral) | yes: a probe with measured refusals of caps holding points up to 100 bands clear. A's own caveat: not measured whether main certifies these bodies through the whole door | not assessable from the reports | **yes, for A** |
| F3 old count survives at 1e-6 | A (inside M2) | no, bilateral | yes, test-gap | once | yes, both | not assessable | no |
| F4 third distance unbuilt | A and B | no, bilateral | yes, contract | once (F5 traces to it) | no, by inspection on both sides | not assessable | no |
| F6 rows describe gone code | B | no, bilateral (A MINOR 7) | no, doc/claim | once | by grep, on B's label | not assessable | no |
| F7 survivor claims stale | B (inside M3) | no, bilateral (A MINOR 6) | no, claim | once | yes, both | not assessable | no |

**Tally: A 1 (F2), B 0.** Both figures are subject to rule 6(e), which the reports alone cannot settle. A's 1 rests on judgement call 1.

## 4. Near misses

- **F6 and F7 (B MAJOR 3)**: MAJOR on B's side only, and demonstrated on B's label. They fail (a), because A raises the same rows at MINOR (m6, m7), and (b), because the class is doc/claim. They are the largest severity divergence in the pair.
- **F4 (third distance)**: MAJOR, contract class, blocking on both sides. Fails (a) as bilateral and (d) as by inspection.
- **F1 (gate red)**: MAJOR and demonstrated on both sides. Fails (a) only.
- **F2 in reverse**: if B's claim-13 nuance is read as raising the defect, F2 is BILATERAL (MAJOR vs NOTE in passing) and the tally is A 0, B 0.
- **F15 (budget skips the walk)**: code class and a possible wrong verdict name on a crossing pair, but MINOR on both sides, bilateral and by inspection.
- No unilateral MINOR is of code, test-gap or contract class and demonstrated: the five unilateral-A MINORs (F8 to F11, F17) are all claim-only, and B has no unilateral MINOR.

## 5. Not coded

Observations that assert no defect in the unit:

- A claim 4: a face with every cell `Outside` and no boundary reads `Undecided`, not Clear (conservative; given as a fact).
- A claim 7 / B claim 5: the `L ≥ band` mutant survives and is dead for soundness. Both report it as rightly surviving.
- A's corrections to its dispatch brief: the brief's two-ask premise, "a cone does have a form here", and the Gauss-Newton steps being `nearest_in`.
- A claim 9: one author mutant not rebuilt ("circle height in world coordinates"); slow rows run under no mutant. B claim 9: `part_unread` survived on B's set, with the fin crown not run under it (A has it red on the fin crown). These are limits of coverage, not findings.
- A claim 14 / B claim 14: neither could find the full 15-key list. A attributes which reading cleared each named row; B did not. All named rows pass on both.
- B claim 6: the lune rows' timings and verdicts match main.
- B claim 2: a cone face has no placement and no plane part (stated as a fact; A says the same in claim 2).
- Both reports' positive results: no path clears a part that should refuse; floors hold at singular sets; the 785-row differential (A) and six-body spot-check (B) match.
- Rubric scores: identical, 3 / 3 / 2 on both sides.

## 6. Judgement calls that would move a count

1. **F2, UNILATERAL-A or BILATERAL. This one decides the tally.** B's claim 13 states the mechanism ("a count reaches a verdict only through WITNESS_CELLS exhaustion") and B's Spec deviations say wholeness refuses as `Budget` where DESIGN lets a face refuse only where every point is decided in-band. I coded UNILATERAL-A because B marks claim 13 "Held", never says a face with clear points is refused, reports no depth, chart or sample dependence, and files only the label (F13). Read the other way, F2 is BILATERAL (MAJOR vs NOTE in passing), unilateral-A MAJOR falls to 0 and the tally to A 0, B 0.
2. **F3 split from F2.** The old-count survival at 1e-6 is a test gap both state, so I split it out as bilateral. Folded into F2 it would disappear as a row (45 findings, 27 bilateral) without changing the tally.
3. **F5 split from F4.** Both reports say the two-shared-vertices shape is the same rest-of-edge clause. Under rule 6(c) it could fold into F4: 45 findings, 27 bilateral.
4. **F6 and F7 split, and both coded bilateral.** B carries the stale rows and the stale survivor claims in one MAJOR; A in two MINORs. Merged they are one bilateral row with the same divergence. B's three extra lever rows and A's extra items (F8 to F11) are coded as extra sites or separate unilateral MINORs; folding F8 to F11 into F6/F7 as "stale filings" would cut unilateral-A MINOR from 5 to 1 (F17).
5. **F8 and F9 split.** Both come from one sentence pair in A's m6. Merged as "provenance of the mutant evidence", unilateral-A MINOR is 4.
6. **F12, F13, F14 split.** A's m1 and B's m1, m2, m7 cut the refusal-text material differently. I split by defect: the sliver text, the wholeness label, the silent fixed counts. Merging F13 and F14, as B's m1 does, gives one bilateral row at MINOR/MINOR.
7. **F14 severity on A's side.** A states it in a claim note and a `sure` Style bullet, not in a MINOR. If A's m1 sentence on a "search exhausted below the budget" is read as covering it, F14 is MINOR/MINOR and the divergences fall to 5.
8. **F21 and F22, in passing.** A lists the mutants as red on the fixture row only without calling it a gap. Under the convention above that is BILATERAL. Read strictly, F21 is UNILATERAL-B NOTE (B NOTE 4) and F22 is not a finding at all.
9. **F29 and F43, one door or two findings.** A says an invariant behind `with_near_run_start` is unasserted; B says the door itself is a questionable knob. I coded two unilateral rows. As one bilateral row (NOTE vs style) the counts are 45 findings, 29 bilateral, unilateral-A NOTE 1, unilateral-B style 3.
10. **F31, F32, F33 coded at all.** Pre-existing reds and a non-reproducing mutant count are observational. Left uncoded, unilateral-A NOTE is 1 and unilateral-B NOTE is 1 (or 0 without F33 as well).
11. **F6's demonstration.** B labels a zero-hit grep DEMONSTRATED. I recorded it as EXEC on B's label; it does not affect the tally because F6 fails (a) and (b).
12. **F2 criterion (d).** A demonstrates refusals of faces holding clear points through the ask alone and says the whole-door comparison with main was not measured. I counted the probe's measured refusals as demonstration of the defect A asserts (claim 13 falsified), not of a regression against main.
