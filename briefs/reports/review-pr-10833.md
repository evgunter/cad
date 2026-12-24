Review of PR 10833 (part G, `geom-brep`), at the frozen head `f1799818c`

Line numbers are the frozen head's. While I worked, the PR's branch moved on by one commit, `b3eabcd58` (six lines in `gap.rs`: a gap that is no number keeps its margin). I read that diff and did not test it. No finding below depends on it.

## Verdict: APPROVE-WITH-FIXES

I found no answer that moved. What needs fixing is how some refusals are told: one path to a spent cap is still told as a limit, on a real body (F1), and the "no floor" claim for the wedge is false (F2). I would fix F1 and F2 before merge, or schedule F1 with its description corrected. The rest can be small edits.

Rows are on `scalar/review-stop-says-geom-brep`, commit `071e4f755` (one commit on the frozen head). It adds three rows: **two are red at the frozen head on purpose** (F1, F2) and one passes (F4). Don't merge it as it stands.

## Findings

**F1. MAJOR. A carried section whose march ran out of the search's cells still says it is not a cap, and the PR misdescribes what happens.** The missing cap is DEMONSTRATED; the effects on readers are BY-INSPECTION. Confidence: sure.
- `CarryRefusal::ran_out` (`pair_section.rs:4175`) passes on `SsiError::ran_out`, which is `None` for `CellBudget`. `whole_reading_refused` (`pair_section.rs:1609`) maps the same error to `Spent`, because "no reader of a section holds" the domain. That reason holds here too, so one cap says two things depending on which door read it.
- Reproduce: `a_march_out_of_the_searchs_cells_is_a_spent_cap_to_its_carrier` (red: `None`, expected `Some(7)`).
- What readers do with it:
  - `boolean/mod.rs:6494` stands it as `Refusal::Limit`.
  - `section_cert.rs:1941–1957` gives `Unmarched`.
  - `boolean/ops/interior_cuts.rs:256` gives `Ok(None)`, so the stop is swallowed. I found no input that takes a spline march through that door.
  - `step-import/src/build.rs:1206` takes its "unbuilt" arm.
- **A real body reaches it.** `sweep/tests/mate7a_r1_probes.rs:417–437` pins the long stem ∪ arch at `GermSectionUnbuilt{Carry(March(CellBudget))}`, in both orders. I read that row and did not run it.
- The PR body and the tracker row (`a-reached-cap-…md:529–530`) say `section_cert.rs` tells it as `Section::Intractable`. The code says `Section::Unmarched`.
- Both hand it to part T, but the missing arm is in `geom-brep`, this part's own crate.

**F2. MINOR. (b) is false: a wedge span can be refused where no cut would ever carry it, and it is told as a spent cap.** DEMONSTRATED. Confidence: sure.
- `edge_wedge.rs:1082` says a shorter span's bound "rises to its station's own sine, which is read definite". The station's sign is read on one reading (`about`), while the bound is held to the stored sine `x`, and the two can have opposite signs. `kept_across` keeps no more than `x`, so with `x < 0` no halving helps.
- The existing fixture of `the_turn_bound_is_held_to_the_stations_sign` reaches this: `x = −1.3e-3`, told as `wedge_span_halvings` spent. With 3 and with 8 more halvings and effectively unlimited stations, the refusal and its margin are identical.
- Reproduce: `a_sine_against_the_stations_sign_is_no_spent_cap` (red).
- The false sentence is in the doc comment and the PR body. The body also uses it to argue that the wedge has no "both" case.

**F3. MINOR. Two sites that carry the cap out of a must-carry read are pinned by no row I ran, and a third has none that I found.** DEMONSTRATED by mutants for `dihedral.rs`, `split.rs` and `chord_join.rs`; BY-INSPECTION for `ops.rs`. Confidence: sure that the rows I ran stay green, likely for the rest of the workspace.
- `dihedral.rs:2184`, `over_span` replaced by `at(Span, diag)`: the `wedge` (51) and `dihedral` (82) filters stay green.
- `topo/src/split.rs:223` and `chord_join.rs:2810`, both set to `spent: None` in one build: the `split` (202) and `chord_join` (94) filters stay green.
- `boolean/ops.rs:4303` has the same shape. Not mutated.
- The row at `ops.rs:13690–13730` builds the refusals by hand, so it checks the words and not the wiring. The body's "24 mutants, each reds the row written for it" does not say that these sites are uncovered.
- I tried 12 cylinder/sphere poses through `must_carry_over_edge` to write the missing row. All answered `Transverse`, so I have no input that reaches it.

**F4. MINOR. `CarrierUnread::Floor` is said where more cuts answer, and its doc is untrue in that case.** DEMONSTRATED. Confidence: sure of the behaviour, unsure that a body reaches it.
- `chart_singularity.rs:492–493` says the interior sample nearest the point "decides clear of it". At line 1107 (cuts spent and one span at its floor) no such sample was decided.
- A point exactly on the arc reads `cap` from 1 cut, `floor` from 24 and **`On` from 28**. A point 2e-9 off reads `floor` from 24 and `in band` from 42.
- This follows the brief's rule that a search ending at both says the floor. But the word says that more work would not help, and here it does. The production cap is 16,384 cuts, and I know no body that ends at both there.
- Row: `a_floor_said_past_the_cap_can_be_answered_by_more_cuts` (passes, records the fact).

**F5. MINOR. `line_patch`'s cell count says the cap although stretches had already stopped at the floor.** DEMONSTRATED. Confidence: sure of the fact, likely that it should be disclosed.
- `line_patch.rs:1265` returns `Whole(Spent(patch_cells))` whatever is already in `unread`. In the one `line_patch` row that reaches it, **2,022 of 4,751 unread stretches were at `Floor`**.
- The module docs state this choice and give a reason. The body ("the floor is asked first") and the row (line 407: "a search that ends at both says the floor") state the opposite without an exception. `gap.rs` does the reverse: a held floor wins over the spent cells.

**F6. NOTE. The arm for a turn never bounded is pinned by no row I ran.** DEMONSTRATED. Confidence: sure for those rows.
- `edge_wedge.rs:1191` (`cause.margin.is_invalid()`): with the arm dropped, the `wedge` and `dihedral` filters stay green.

**F7. NOTE. "Which aborts" holds for `SectionError::refusal` only.** BY-INSPECTION. Confidence: likely.
- In the Boolean, `Unaccounted` was `Limit` at the germ and `CurvedPairUnsupported` at the guard. The change is right; the sentence is wider than the fact.

## Claims

1. **No answer moved: held, by inspection.** Every changed branch is already on a refusing path. I did not compare base and head at three ε (see "Not executed").
2. **The floor is a floor: falsified in `sampled_near`** when the cap is also spent (F4). Not falsified in the gap: 42 poses at 62 caps each gave no floor that later became an answer.
3. **The cap is a cap: held, with F2 excepted.** Walls leaning 0.003 and 0.0003 are refused at the shipped cap and answer `Crease` with 2 and 7 more halvings. I found no spent cap that picks a value.
4. **Which is asked first: held per cell** in the gap, the patch and the carrier. **Not held for the patch's whole walk** (F5).
5. **Every consumer: falsified by F1.** I also followed the consumers in `topo`, `sweep`, `step-import`, `editor-core` and the Python tags:
   - The doors that keep only a margin are the ones the filed issue names.
   - `offset_axial.rs:2916` and `:3459` (`unreachable!` on `Spent`) are safe: their callers use closed forms with no sweep.
6. **The words are true: mostly held.** The exceptions are F2 and F4. The new public variants are named in the body.
7. **What was left as is: held for `crossing_refused`, tier 3 and the filed doors. Not held for the item given to part T** (F1).
8. **Rows can fail: partly.** Three mutant builds survived (F3, F6). I did not repeat the author's 24.
9. **The tracker row: truthful except** the `Intractable` line (F1) and "a search that ends at both says the floor" (F5). `work.py lint` passes.

- **(a) Held, by inspection.** Past the cap, the cell asked for its floor is already open, and both outcomes refuse. What is recorded on the refusal can change. The drive bisects either way, since any other failure falls to `_ => Bisect(Failed)`.
- **(b) Two caps: held. No floor: falsified** (F2).
- **(c) Held where the section itself is read.** I saw no answer change.
  - The Boolean's germ goes from `Limit` to `Unsettled`.
  - STEP import goes from `unbuilt` to `BuildSpent`.
  - `offset_derive.rs:1080` now carries a torus gap's stop as a closed verdict, and `replace_face` refuses it as unsettled.
  - The carried section is the exception (F1).

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6. Not exercised: Q7, Q8. **S1 and S2 matter most.**

- **S1 (Q1), sure.** One question, "is this `SsiError` a spent cap to someone reading a section", is answered in two places: `whole_reading_refused` (`pair_section.rs:1609`) and `CarryRefusal::ran_out` (`:4175`). They already disagree, and that is F1. The class is a cap rule kept beside each reader rather than with the error.
- **S2 (Q2, Q5), sure.** Two doc comments carry an argument that the code does not enforce, and both are untrue in a reachable case: `edge_wedge.rs:1082` and `chart_singularity.rs:492`. The class is "this cannot happen" reasoning written as documentation, with no row that tries it.
- **S3 (Q3), sure.** The topo row for uncarried spans (`ops.rs:13690`) builds each refusal by hand. It tests how a refusal reads and not whether a walk produces it, and its place beside the producers suggests otherwise.
- **S4 (Q1), likely.** `Unsettled::Exhausted` and the new `Unsettled::Spent` both mean that a count ran out. `spline_face.rs:1217` still produces the first, without a token, so a reader has to know which walk it came from.
- **S5 (Q1), likely.** `chord_join.rs:1206` matches on `spent` to choose an ending, while `merge_faces.rs:1625` calls `span_ending` for the same choice.
- **S6 (Q4), likely.** `SEARCH_CELLS` (`pair_section.rs:1587`) names every `CellBudget`, but `spline_implicit/sides.rs:114` raises that error for stretches of a wall's side. The refusal then names a count that did not run out.

## What I executed

- `geom-brep` lib tests, by filter only: `wedge`, `dihedral`, `line_patch`, my probes and my three rows. All passed except my two red rows.
- Probes: the carrier at 24 poses with 1–599 cuts; the gap as in claim 2; the wedge at three leans with 0, 2, 4 and 7 extra halvings; the patch's stretches at its cap.
- Mutants: two in `geom-brep`, each alone; two in `topo`, together in one build.
- `python3 scripts/work.py lint`, and `cargo fmt --check` on `geom-brep`.

**Not executed:** a base-against-head comparison at any ε; any `sweep`, `step-import`, `editor-core` or Python test; the full `geom-brep` or `topo` suites; clippy, on the PR or on my rows. My `cap` filter on `topo` hit its time limit with no result.

## Deviations

- **Disclosed: a one-byte `SpanCap` held instead of the token.** Better than the brief: the token is rebuilt exactly, and it avoids the clippy size limit.
- **Disclosed: the rung stays `Span`.** Better than the brief, since tier 3 and the rim's routing branch on it.
- **Disclosed: `crossing_refused` left as it was.** Fine, for the reason given beside it.
- **Disclosed: the doors that keep only a margin.** The follow-up is filed.
- **Disclosed but wrong: `CarryRefusal::March(CellBudget)` left for part T.** Owes a fix here or a scheduled follow-up with the description corrected (F1).
- **Silent in the body and the row, stated in the module docs: the patch's cell count says the cap over floors already met.** Owes one sentence in each (F5).
- **Silent: a wedge span that no cut can carry is told as a cap.** Owes a fix (F2).
