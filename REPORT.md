# Review of PR 11786, "A screw sweep's STEP file is read back at any number of turns"

FULL review (H). Frozen head b77101a6ede, against merge base 465e6dda5c2. Nothing in the unit was changed. Probes: `review-probes/screw-step/`.

## Verdict: NOT-MERGEABLE-AS-IS

The geometry holds: no wrong enclosure, no wrong class, no wrong memo answer, and every screw I sent out alone came back right, but for one 3e-8 of a turn past whole, which is refused. Two things stop it. Files that main reads are now refused (M1), and the new round trips cannot finish in the nightly's least-ε row (M2). Both look small to mend.

## The claims

| # | Claim | Result |
|---|---|---|
| 1 | Cells enclose | **Held** |
| 2 | One key, one answer; memory | **Held** |
| 3 | Classes against main | **Held**: none wrong; 1 of 646 decided on main is now undecided (N1) |
| 4 | The walk is bounded | **Held**, but dear for a short edge on a long carrier (m1) |
| 5 | Recognition | **Broken** for a face trimmed from a longer band (M1). Held for walls of a period or less, but for one ball case (N2) |
| 6 | Other screws round trip | **Held** for import, cells, volume, mesh. No boolean succeeds (N3) |
| 7 | Import times | **Held** |
| 8 | Tests can fail | **Partly**: 11 of 18 mutants survive (m2) |

1. 1e-9: 92 404 cells, 277 212 samples, 236 754 curvatures, 26 608 cells of weights one, half the charts boxes, 0 bad. 1e-6 and 1.37e-12: 40 258 cells each, 0 bad. `Sym` was read, not run.
2. 26 188 keys built from charts sharing windows, 1282 hits, all across charts, 0 bad (1e-9 and 1.37e-12). By reading: 256 MB a memo a thread, cleared whole when over. Nothing else read in `cut` is missing from the key.
3. 1554 pairs of spline faces on both builds (1033 at 1e-9, 235 at 1e-6, 286 at 1.37e-12), ordinary and near tangent. `window_normal_turn` on 237 charts: never lost an answer; up to 1.65 times looser at quarters, 1.08 at eighths.
4. Worst built, 1e-9: two 8000-point coils 3ε apart, 11.5 s before `Exhausted`; no walk on main at that size took over 2 s. Growth is about linear in the knot spans. Peak memory of a run 76 MB against main's 75.
5. 3000 readings at mixed file ε, scales 1e-3 to 10, any pose and start, both ways round.
6. See N3 for the table.
7. 152 `.step`/`.stp` files of the tree: 58.8 s against main's 59.5 s, the same outcome, cell counts and surface kinds for every file. Eleven that looked slower or faster, best of 6 twice: level within noise.

## MAJOR

**M1. A wall whose surface runs past one turn, with a face inside one turn, was read and is now refused.** DEMONSTRATED. `crates/step-import/src/recognize.rs:265-267`, `:283`.
`runs_past_a_period` walks the sides of the whole *patch*, not the face's edges. The analytic chart needs only the face's edges to have an image, and they do. Input (`rv_band.rs`): a unit rod whose cylinder is stated as a rational band of 5, 6 or 8 quarters, or of one turn and 3e-9 or 1e-7 rad, its face unchanged. Main reads all nine variants with the right volume, with and without a pocket in the wall. The head refuses six of the nine, both ways:
- without the pocket: "its B-spline chart has a C⁰ knot ... and the split cannot be placed";
- with it: "recognition at ε_in is ambiguous ... the cylinder estimator is ill-conditioned there (its own conditioning margin, 0e0 m)". The cause is neither, and no message names the overlap.

The user is anyone whose exporter writes a carrier longer than its face, which STEP allows. It contradicts claim 5, and the PR's "What may answer differently" does not list it. How common such files are I do not know: none of the 152 in the tree is one.

**M2. The new round trips cannot finish at the least ε, and the nightly runs them there.** DEMONSTRATED for one test. `crates/step-import/tests/a_screw_round_trips.rs:78`, `:96`.
`a_rod_of_one_turn_comes_back`, the shortest, was still running after 2400 s at `CAD_TOLERANCE_EPS=1.37e-12` (dev build, busy box, about 30 min of CPU). `.config/nextest-nightly.toml` ends a test at 1800 s, and `nightly.yml:810` runs the slow set at that ε. The stack is at line 96: the import is done, and the volume of the body that came back is being measured at `pinned_resolution`, which is 1024ε. The two-turn rod also passed 13 min in a release build, in the same call. The other four tests are longer, so I expect all five red each night (read, not run). At 1e-6 my two-turn rod and spring passed at about their 1e-9 times.
Also at the default ε: the twenty-turn spring's stated 1162 s leaves a factor of 1.55 to the 1800 s limit. The PR says that no test was run on the head, and does not say that these were not run at the other ε.

## MINOR

**m1. The walk's budget counts the whole carrier's knots, not the span's.** DEMONSTRATED. `crates/geom-brep/src/curve_pair/walk.rs:1754`, `:1831`.
An edge over one knot span of an 8000-point coil gets the budget of the entire coil. Such pairs 3ε apart take 6.1 s (degree 2) and 6.9 s (degree 3) before refusing, against 0.05 s on main; at 200 points 0.15 s against 0.04 s. The constant's own reason, "what the walk reads grows with their length", is about the span. A body cut into many short edges on one long thread pays it per pair.

**m2. Decisions no fast test holds.** DEMONSTRATED by mutants, 1e-9. Caught: the coarse arm let to cut its own cells; never refined; cell weight left out; unbounded budget; an uncut cell sent down the native-degree path; the higher degree kept; the area's factors swapped. One test, `an_integral_walls_cells_are_cut_only_where_a_crossing_needs_it`, catches the first two. Survivors:
- `FinerCells::extents` without `v` (`offset_meters.rs:1231`): one span cell answers for another in its row. A wrong bend would follow; this one matters. The lookup is main's, re-spelled here.
- the budget from one carrier only, and 8 pieces a span for 64 (`walk.rs:1831`);
- in `runs_past_a_period`: 2 steps a span for 8(p+1); 1.5 rad allowed past a period; metres left out; the last angle dropped at a pole; in-band read as within; one `v` side never asked. The tests step from 4 quarters to 5, so nothing between is asked.
- the degrees left out of the key, and the outer knot at each end. I could build no practical pair that these confuse, so they are near equivalent. The PR discloses the degrees.

The first three survivors were run over the full fast sets, the period ones over `step-import`'s, the key ones over the nearby tests only. The slow set was not run on any mutant.

## NOTE

- **N1. A crossing main decided is now undecided.** DEMONSTRATED. `rv_classes` seed 0, pair 21: cubic, one span, scale 0.01, sine about -0.69, reach 0.1. Main says Negative; the head escalates in band, its turn bound looser by 0.1 %. The PR says "in principle"; it is real, and rare. No pair went the other way.
- **N2. Balls are asked about the wrong axis at times.** DEMONSTRATED; the cause is read. `recognize.rs:940`: a zone's axis is its mid `du`, so one way round the candidate's axis is not the one the patch winds about. Of the ball patches wound more than once, 134 readings were still promoted and 58 were not, so "a patch that goes round its kind more than once stays NURBS" (`:46`) is not true of balls. Main promoted them all. The same mismatch can lose a zone that passes one turn by only 0.9ε, since the angle's excess is multiplied by the side's greatest metres, taken elsewhere on it (`:325`).
- **N3. Screws the author did not run**, 1e-9 unless said. Cells the same, volume within its pad of the closed form, mesh watertight, for: rod 1 right, 2 left, 3 right started 0.3 of a pitch along, 2 on a leaning axis, 1+1e-6 left and spun, 1+1e-7; spring 2 right, 3 left, 1+1e-6 spun; tapered section 2; offset triangle 2 left, leaning; round wire 2; twisted square bar 2. Rod 2 left and spring 2 right also at 1e-6. Import 19 s to 277 s on a busy box.
  - A rod of 1+3e-8 turns is refused as in band (1.7e-9 m). Honest, though the kernel built it.
  - Two rods in one file, apart or in line: read, two solids. A rod inside a spring: refused typed, "cannot yet tell whether curved faces of two parts touch". Main refuses that file at the first solid.
  - A small notch in the returned spring's wall refuses typed (`PierceCurvature`, in band), and the native spring refuses it too (`CurvedPairUnsupported`). So no boolean on a returned body succeeded.
- **N4.** No gate ran on the head: the PR is a draft and its test jobs are skipped. My runs are below.

## Scores

- **Structure: 4.** `SpanCells`, `cut` and `key` put the reading and its key side by side, which makes claim 2 checkable. The period walk is the weak piece.
- **Test quality: 3.** The key and cell rows are sharp. The period rule and budget are barely held, and the round trips fail one ε row.
- **Honesty of docs: 4.** The PR discloses looseness, unrun tests and stale times unprompted. It misses M1 and M2, and the module header overstates balls.

## Style

Exercised: Q1, Q3, Q5, Q6, Q7, Q8. Q2 and Q4: looked, nothing beyond what is above. **Bold** marks the ones that matter most.

1. **Q1, likely. A second unwrap of chart angles.** `recognize.rs:303-311` against `chart.rs:232-250`. Both lift a chain of points through `uv_of` along each periodic angle. `image` refuses when samples are too sparse to unwrap; this one silently takes the nearest period. Two readings of "how far round does this run" with different failure rules will drift.
2. **Q1, sure. A third hand-written key.** `patch_bound.rs:1318` beside `chart_key` (`offset_meters.rs:1348`) and `memo::Words` (`memo.rs:24`, "One spelling of a key made of records and lists"). The bracket-to-bits step and the NaN rule are spelled again, and the prose, not a type, keeps them the same. The class is memo keys built as a bare `Vec<u64>`.
3. **Q6, sure. 64 rests on a measurement nothing takes again.** `walk.rs:1740-1751`: "at most 13 pairs a knot span", on two shapes, at one ε. The code computes with it, and no row or register goes red when the 13 moves. The mutant at 8 passes.
4. Q1, sure. `knot_spans` (`walk.rs:1754`) counts non-empty spans by hand. `breakpoints().count() - 1` is that number at `chart_cover.rs:308`, and the filter loop is also at `patch_bound.rs:1490`, `one_net.rs:391` and `wall_touch.rs:277`. The class is "the non-empty spans of a knot vector", with no one home.
5. Q7, likely. `FinerCells` (`offset_meters.rs:1213`) finds a span cell by the bits of its extents, through a hash map, because `PatchCell` does not carry the index that `SpanCell` has. A lookup by float bits is the thing the `extents` mutant broke unseen.
6. Q5, likely. `beside_edge(net, cut)` (`offset_meters.rs:991`) ignores which coarse `cut` is asked on an integral chart and reads whole span cells. The argument means something for one kind of chart only.
7. Q5, sure. `recognize.rs:281`: "a side it reads short is still refused at the kernel's own period gate" defends one direction only. A side read long, or a patch longer than its face, is the direction that breaks (M1).
8. Q3, likely. `a_band_wound_more_than_once_stays_nurbs` (`recognize.rs:1731`) asks for `None` on any non-promotion, so an ill-conditioned estimator passes as "wound too far". It cannot tell the new rule from an unrelated refusal.
9. Q7, unsure. `cells_weight` (`offset_meters.rs:1394`) adds the size of a `(usize, usize, Vec)` that is no field of what it weighs. I took it for the `Rc`'s two counts and its vector; a reader has to guess.
10. Q8, unsure. `.config/nextest.toml` gains five more hand-timed rows and one more very long filter line. No single diff shows how large that file has become (over 6500 lines).

## What I ran, and did not

- Fast sets (`--profile ci`) of `geom-core`, `geom-brep`, `step-import` on the frozen head: **6922 passed, 0 failed, 1166 skipped**, at each of 1e-9, 1e-6 and 1.37e-12.
- Probes in release on head and main, one build of each; 18 mutants in a dev build.
- Not run: the unit's five slow tests, but for the one in M2; screws of 20 turns; `Sym` scalars; one turn of round wire (cut off by my time limit); a turn-and-a-hair at the other ε; the slow set.
- Timings are from a shared 4-core box with other builds beside them, except where I say best of 6.
