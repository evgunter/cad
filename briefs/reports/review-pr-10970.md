# Review: PR 10970, check 6 refuses a spline side it cannot read
Frozen head `43f05fefda`, base `506aa77356`. Rows: `scalar/review-spline-side-unread` at `8099b70fed`, pushed.

## Verdict: APPROVE-WITH-FIXES
I found no body that passed `validate_geometric` on base and refuses on head. The fixes are to text (1, 2) and one missing row (3, written on my branch). Finding 1 needs a decision: one sound body that `topo::geometric` passed now refuses.

## Findings

**1. MINOR, DEMONSTRATED, sure. A sound cup loses `topo::geometric`, and the text says that no such body exists.**
- The body is the PR's own cup, plus a wrap edge from the rim to the point, so that a vertex stands at the point. Tiers 1 and 2 are `Ok`.
- `topo::geometric` (`validate.rs:7913`, public, makes no check 7): base `Ok`; head refuses with `SplineSideUnread { Chain(NoClosedLift) }` as the only finding. The same under either bit.
- `validate_geometric` refused it on base too, but only at check 7 (`VolumeUncomputable`).
- So these are false: the RESTFRONT row's "it is refused for its point as well … Once the point is admitted, the side has to be read" (`a-wrong-sense-spline-wall-whose-windings-…`, last section), and the PR body's "No body that passed is refused". A vertex at the point already admits it.
- Reproduce: `a_cup_with_a_vertex_at_its_point_is_refused_for_its_side_alone`, green on head. The base result came from an example that I did not commit.

**2. MINOR, BY-INSPECTION, sure. "The one door that a dual can ask" is not the only one.**
- It is in the PR body and in the closed row `a-spline-loop-whose-rows-do-not-lift-…`. `topo::geometric` (`validate.rs:7913`), `contact_marks_structural` (`:9008`) and `validate_pseudomanifold_structural` (`:13463`) also admit a dual, and `geometric` makes no check 7, so the reason given does not cover it.
- The conclusion held where I probed it, for another reason. A rod with its top on a flat spline sheet, base only: at `Dual64`, `geometric`, the structural door and the marks door already refuse with `SliverDihedral` (margin invalid).

**3. MINOR, DEMONSTRATED, sure. No `topo` lib row that I ran pins the `RanOut` arm.**
- Two mutants survive: `RanOut` passing in silence, and `RanOut` told as "no way through yet". They survived the PR's rows and a wider run of 999 lib tests chosen by name (all of `validate::` among them). I did not run `sweep`'s rows on them.
- `a_reached_cap_reads_no_side` pins the reader, not the refusal.
- My row `a_reached_cap_is_refused_as_work_that_ran_out` is green on head and red under both.

**4. MINOR, DEMONSTRATED, sure. `RanOut` offers a lever that cannot help a face of many edges.**
- A sound round face of 60,000 edges reads `Positive`. The same face of 66,000 edges ends `RanOut`: each edge is at least one piece and the cap is 65,536.
- Its sentence ends "Recourse: loosen the tolerance, as a last resort". No tolerance lowers the count of edges. The words are the shared `KERNEL_LIMIT_RECOURSE`, so this is about where they are used.
- This is a sound face that refuses, beside the known `NotFound` miss. I did not build a whole body of that size.

**5. MINOR, BY-INSPECTION, likely. A face that is too thin gets no hint that widening it would help.**
- `NotFound` says "no point inside it is found clear of its edges … There is no way through yet", with the margin and the band.
- The planar twin, `LoopTurnWhy::Thin`, says "make the loop wider where it is thin, or tighten the tolerance". Not blaming the face is right, since the search can miss. But at 1.5ε high, widening is the way through, and the sentence says that there is none.
- New wording would be Ev's to agree.

**6. NOTE, BY-INSPECTION, sure. A ringed face that check 6 refuses is read again.**
- `orientation_refused` (`validate.rs:11036`) lists `LoopRoleInverted` and `CurvedSenseInverted` only. Check 9's region arm (`:10675`) therefore reads a `SplineSideUnread` face again, loop by loop.
- The result is two findings for one defect, as the changed rows of `one_region_on_a_spline_sheet` show. The second is often the more useful one, so skipping it may be wrong. Nothing says that it was weighed.

**7. NOTE, BY-INSPECTION, unsure. `Unlifted` could stand alone where one stored joint is missing.**
- The pcurve audit gives no finding for a missing joint whose decided one reads. I found no shipped writer that leaves one.

**8. NOTE, DEMONSTRATED, sure. A red row that is not this PR's.**
- `offer_rows::every_withdrawn_tolerance_stays_withdrawn` fails at head. The tracker has it open as a main-red row since 2026-12-11 (`work/green/main-red-a-withdrawn-offer-meets-…`), with the same case and message. I did not run it on base.

**9. NOTE, DEMONSTRATED, sure. CI has not tested the frozen head.**
- When I looked, `gate ok` was green, but every test, lint and python job on that commit was `skipped`. The PR body says that its local runs are still "being completed".

## Claims
1. **No sound body starts to refuse: falsified as worded, held at `validate_geometric` for all I built.**
   - Exceptions: finding 1 at `topo::geometric`; findings 4 and the known miss at the reader.
   - Base and head agree, all `Ok`, on a lofted wall cut by a 12-point star and a 12-tooth gear, and on the plugs of both (up to 52 edges on a face).
   - Head only, all `Ok`: nine square holes in the walls (40 edges on one), a 5-point star and its plug on square and round lofts, slab and tee at 1000ε, a knotted loft's tee and bridge at 1000ε, a closed wall whole.
   - Thin faces at the reader: 0, 1.5 and 1.99ε are `NotFound`; 2.01ε reads.
   - Thin cuts by booleans at 2.5 to 40ε say nothing here: the boolean or the fixture refused first in all but one. The round tee at 10ε refused at validation with `TiedVertexUnread`, not with this finding.
2. **`Unlifted` and `Chain` never fall on a sound body: falsified for `Chain`** (finding 1). `Unlifted`: not settled, no counterexample (finding 7).
3. **At a dual: the reason is falsified, the conclusion is not settled** (finding 2). A lofted body at a dual passes `geometric` on head. The rod was not run on head.
4. **Exempt causes: held, by inspection.** Every production door runs the closed tiers before check 6, and check 1 speaks for a pending face in the same battery. `Unencoded` loops bound two bands, one under each bit. Two such loops that cross still pass check 6, as they did.
5. **Class and sentence: classes held; sentences, see 4 and 5.** `NoOneRegion` needs a point clear of every edge that is wound otherwise, so a touch within ε should not cause it (likely). I saw no new recourse wording: the endings are existing ones.
6. **Matches on findings: held for what I read.** `finish.rs`, `confirm_only.rs`, `finding_solids.rs` and `tags.rs` have explicit arms. STEP import passes findings through whole. The document's `at_rest.rs` was only grepped, and the viewer was not read. `orientation_refused` is finding 6.
7. **Cost: held for check 6.** Base made the same `chart_side` call and dropped its error, so the PR adds no search there. The second reading of a ringed face is also as on base. In a debug build, the 66,000-edge refusal takes 20 s. I did not time a body with many unread faces.
8. **The rows pin it: falsified for `RanOut` only** (finding 3).
   - Red, as they should be: `NotFound`, `NoOneRegion`, `Unlifted` and `Chain` each silent; `NoOutline`, `Unencoded`, `Pending` and `NotSpline` each refused; `NotFound` told as `NoOneRegion`, as a defect, or with `RanOut`'s ending; `Unlifted` and `Chain` told as a defect; the whole arm silent; the whole arm told as `CurvedSenseInverted`.
   - **The author's twelfth, `NoOneRegion` told as a limit, is red now**, on `an_unread_side_refuses_unless_another_says_why`.
   - I did not run `RanOut` told as `NotFound`.

## Style
Exercised: Q1 (near-parallels) and Q2 (comments). I did not work through Q3 to Q8. The first two matter most.

- **`spline_trim.rs:1123–1176` and `:1195–1211`, Q1, likely.** `SplineSideWhy` is nearly `ChartSideUnread` again: five of its variants under the same names, with most of the docs restated, plus a hand-written map between them. The class is a private cause enum and a public one kept alike by hand; `side::SideUnread` is a third layer with three of the same names.
- **`validate.rs:1785–1788` and `:9911–9918`, Q2, likely.** `CurvedSenseInverted`'s doc and the check's comment state a posture ("only a DEFINITE disagreement refuses"), and then except spline faces from it. One check now has two postures, and the reason that the analytic kinds keep the old one is not given at either place.
- **`spline_trim.rs:1238–1242`, Q1, sure.** `SIDE` is a constant for the phrase "which side of a spline face its boundary encloses", and the arm just below spells the phrase out again.
- **`spline_trim.rs:1258`, Q2, likely.** The `Chain` sentence drops its cause: six gaps print the same words, "is of a form that is not read". For the cup, what is wrong is that the windings do not sum to zero.
- **`side_reader.rs:50–54`, Q2, likely.** The premise says that check 6 refuses a spline face whose side it does not read, and leaves out `Unencoded`, which passes. `CurvedSenseInverted`'s doc does say it.
- **`one_region_on_a_spline_sheet.rs:326`, unsure.** `got.found.remove(0)` inside an assertion changes the fixture's result, so the assertions after it depend on the order of the checks.

## Executed
- `topo` lib at head: 64 rows matching `side_rows` or `zz_` green; 18 runs (17 mutants and none) over 7 rows; a wider run of 999 rows for none and the two survivors (finding 8 is its only red). The mutants were switched by an environment variable and are not on the branch.
- `a_seamless_spline_tube_reads_its_sense`: 5 green, with my cup row.
- The probes named above; `work.py lint` and `payload-rung-sweep.py` pass.
- My branch as committed: `cargo check -p topo --tests` passes. Its two rows ran green before I took the mutants out, with none switched on.

**Not executed:** the changed `sweep` rows, python, clippy, the interval lane; an imported STEP face, a rational or approximating chart, the least ε, a 40-tooth outline. Shell refused in its own offset fit. On a closed wall the star, gear, plug and strip across the seam refused in the boolean itself, and the slab did not finish.

## Deviations
- **Disclosed:** `SplineSideWhy` is not on the façade's list. As `LoopTurnWhy`, and it has its row: fine.
- **Disclosed:** a sound face can refuse as `NotFound`. It has its row: fine.
- **Disclosed:** mutant 12 was not rerun. Settled here: red.
- **Silent:** `topo::geometric` loses the cup (finding 1). It owes a correction to the RESTFRONT row, which is the follow-up that exists; whether its P3 still fits is the program's call.
- **Silent:** the other doors that a dual can ask (finding 2). It owes a correction to the text.
