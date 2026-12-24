# Fix pass: PR 10833, a stop says which it was, `geom-brep`

One review, of the frozen head: APPROVE-WITH-FIXES, 1 MAJOR, 4 MINOR, 2 NOTE, 6 style. No answer moved. Whole: `briefs/reports/review-pr-10833.md`. Its rows are on `scalar/review-stop-says-geom-brep` @ `071e4f755`: two red on purpose (points 1 and 2), one that passes and turns with point 4. Bring them over. All points are taken but where it says otherwise.

**The rule for a search that ends at both was too short in the brief.** It said "the floor". It is: **the floor where what stands at it refuses whatever the rest would say, else the cap.** The test is what more work could change. In the gap a held floor leaves the bound open for good: the floor. In the patch a reader may drop a stretch off the trim, so the cells not yet read decide: the cap. In the sampled carrier any later sample can be on the point: the cap. Say it so, once, where the two words are defined, and have the sites, the body and the tracker row's two sentences (`:407`, `:500`) follow it.

**1 (MAJOR). A carried section whose march ran out of the search's cells is a spent cap** (`pair_section.rs`, `CarryRefusal::ran_out`, `whole_reading_refused`). One question ("is this `SsiError` a spent cap to someone who reads a section?") has two answers (S1). It gets one home, which both read, and `CarryRefusal`'s two arms with it. Then follow it out: `boolean/mod.rs:6494` stands it as unsettled, `section_cert.rs` tells `Section::Spent`, `interior_cuts.rs:256` no longer swallows it, `step-import/src/build.rs` takes `BuildSpent` (see that the arm above it, on `March(…)`, does not take it first). The long stem and the arch (`sweep/tests/mate7a_r1_probes.rs:417`) reach it: run that row, and give it what the refusal now says. It is not part T's, and it was told as `Unmarched`, not `Intractable`: mend the row and the body.
With it S6: `spline_implicit/sides.rs:114` raises `CellBudget` for stretches, so the refusal names a count that did not run out. The count is named by who spends it.

**2. A wedge span that no cut can carry is no spent cap** (`edge_wedge.rs`, `covers`, `carry`). The bound is held to the stored sine, which can stand against the station's sign, and then no halving helps. Where a cap runs out, ask first whether the ends' own bounds would carry the span if nothing turned over it (the carrier's turn and the faces' at zero, the larger of the ends'). Where that is not decided positive, the span is undecided at its margin and names no cap. That is asked only where the walk refuses already, so no answer moves. The doc and the body say it: there is a floor, and this is it.

**3. Sites that carry the cap out of a must-carry read, with no row** (`dihedral.rs:2184`, `split.rs:223`, `chord_join.rs:2810`, `ops.rs:4303`). Twelve poses of a cylinder and a sphere gave no input. Your own leaning walls, refused at the shipped cap and carried two halvings later, are an input for the first; see whether a body with such an edge can be split along it, or merged. An hour on this at the most. For what is left, say in the body and on the tracker row that no row holds the wiring there. The row by hand (`ops.rs:13690`) says that it reads the words and not the walk (S3).

**4. `CarrierUnread::Floor`**: by the rule above, `Spent` where bisections were wanted past the cap. Mend its doc, the walk's, and the row at `:2114`.

**5.** The patch is right as it is. The body and the tracker row say what the module docs say.

**6.** The arm for a turn that was never bounded: a row, if one is a few lines; else say that none holds it.

**7.** "Which aborts": of `SectionError::refusal` alone.

## From your own reports

- **A control point that is no number**: `Walk::extent` answers NaN where a coordinate is not finite, and a cell so read refuses the patch `Whole`, as unreadable. One row: one bad control of four, NaN and infinite.
- The pipe's row (`a_pipe_along_the_cores_tangent_places_its_folds_within_the_band`) gets its arm for `Section::Spent`.
- **What PR 10765 says of three of your sites** (it is on main): `CLOSE_DEPTH` is construction, so what you call its floor is a bound whose spending picks; `CELL_DEPTH`, `GAP_CELLS` and `GAP_FINEST` are on its row. One reading each, in the code and on the row.
- `doors-that-keep-only-a-wedge-escalations-margin-tell-an-uncarried-span-as-in-band` is P2 while no body is known to need it. Say that on the row.

## Style

- **S2** falls to points 2 and 4. Look once for others of the class in your diff: a doc that says "this cannot happen", with no row that tries it.
- **S4.** `Unsettled::Exhausted` beside `Unsettled::Spent`: where a budget is the kernel's (`spline_face.rs:1217`, `composite/walk.rs:702`), it is `Spent` with its cap. Where the budget is implied by the halvings, it cannot run out, and the arm says so. If nothing is left that makes `Exhausted`, it goes.
- **S5.** `chord_join.rs:1206` asks `span_ending`, as `merge_faces.rs` does.

## Then

Merge main once. Run what can tell you something: clippy of the workspace with every feature, the gates, the doc gate, the fast sets of the crates in which code moved, the long stem's row and the pipe's. Report the head, how each point ended, what is red and what has not run. I read the delta and merge on that. The parent row stays open.
