# Review: PR 11045 at `4fe5c936e16`

**Verdict: APPROVE-WITH-FIXES.** The chain (`crossing_run`) is right: I could not make it answer wrongly. The curve-pair table still has the row's defect for edges over about a metre, and the PR and the closed row say it is gone (MAJOR-1). In a trial, deleting the one gate cured it and turned no test red that I ran. The new tests also leave half of `crossing_run` unpinned (MAJOR-2).

All probes are on branch `censusread/small-sine-review-X-probe`, head `fa1476b192b`: `census/segment_fuzz.rs` mod `probe`, `census/small_sine_bodies.rs`, and `census/old_chain_probe.rs`, which is main's chain copied in behind a switch. Runs were local, at ε = 1e-9 for whole bodies and 1e-6, 1e-9 and 1e-12 for pairs.

## MAJOR

**MAJOR-1. The table still calls a T contact a crossing, at any edge length past about 1 m.** DEMONSTRATED (`probe_long_t_contacts`, `probe_body_long_t`).

- **Where:** `crates/geom-brep/src/curve_face/carrier_distance.rs:1064-1069`.
- **Cause:** `run_on_curve` first decides `EndRunRead::Plane` on `turn.norm()`. That is a bare sine, read against a band in metres. The pose's screen levers the sine by the length. So a pair with `Kε/L < sin φ < Kε` passes the pose as a crossing, is then "not certified" here, and the crossing stands beside the end's touch.
- **Why the PR missed it:** every draw in the PR's tables and in `a_pair_far_out` (`segment_fuzz.rs:491-492`) stops at 1 m.
- **Measured:** 1,500 T contacts a line, tilt 30 to 3,000 bands over the shorter edge, crossings decided by the table at `f64`:

| ε | out | edges | wrong | with the gate removed |
|---|---|---|---|---|
| 1e-9 | 900 m | 1 mm to 1 m | 0 | 0 |
| 1e-9 | 30 m | 1 to 300 m | 89 | 0 |
| 1e-9 | 900 m | 1 to 10 m | 10 | 0 |
| 1e-9 | 900 m | 1 to 300 m | 96 | 0 |
| 1e-12 | 1 m | 1 to 10 m | 11 | 0 |
| 1e-12 | 900 m | 1 to 300 m | 92 | 0 |
| 1e-6, end up to 0.6ε off | 900 m | 1 to 300 m | 113 (and 113 at `Interval`) | 0 |

- In 31 of the `f64` cases the two segments do not cross inside at all. The chain read 0 on every line.
- **On a body:** two prisms with 100 m sides at 5e-9 rad report `EdgeEdgeCross` beside the `VertexOnEdge`. With 0.5 m sides only the touch is reported. Both long bodies are refused on other findings too, so I have no body that is refused for this alone.
- **Not a regression:** by inspection, main has the same gate on `n.norm()`. But the PR title, "Now nothing on that path divides by the sine", the row's "0" columns and the CPAIR note ("it is 0 of 6,000") all read as closed.
- **The gate protects nothing here.** With it removed, the same battery stayed green: 52 `topo` rows on this ground, 432 other `census::` unit rows and 169 `geom-brep` curve-pair rows. The doc at `:1025` says "whether they run together is the pose's", but the pose has already answered "crossing".

**MAJOR-2. The tests do not pin half of `crossing_run`.** DEMONSTRATED, by mutants over those 52 rows, and over the other 432 where the table says so.

| Mutant | Result |
|---|---|
| swap Zero and Positive in the ends' reading | red (4 rows) |
| nearest point not clipped to the edge | red (5 rows) |
| **never read either edge's stop end** (`census.rs`, the `for end in x.ends` loop) | **green**, also over the 432 |
| **drop `EdgesBeside`** | **green**, also over the 432 |
| decide a crossing with a reading still held | green |
| `run_on_curve`: least for greatest | green, in `geom-brep` too |
| `run_on_curve`: read the end alone | green, in `geom-brep` too |

- The stop-end mutant decides a wrong crossing on about a third of my pairs (206 of 600 at ε 1e-6). The PR's fuzz always starts the touching edge at its start, and swaps the two edges but never reverses one. Reversing each edge in `the_ends_places_decide_…` and in the seven pinned pairs closes it.
- `EdgesBeside` has no row that needs it.
- I ran no integration tests against the mutants.

## MINOR

**MINOR-1. The new fuzz row is red at random on a correct tree.** DEMONSTRATED.
- `segment_fuzz::the_ends_places_decide_a_crossing_across_the_box` failed 1 of 60 runs at effort 1, and 1 of 3 at effort 20.
- Seeds: `CAD_FUZZ_SEED=0xa4f8a59d9a152cbf CAD_FUZZ_EFFORT=1`, and `0xcc49f9f14d3e394a` with effort 20.
- Both failures are the table at ε 1e-6, 900 m out: "a crossing at an end". From my oracle's like cases, one end is Zero and another is in the gap. The table then refuses, and the crossing it had already found stands unjoined.
- That is the known `restfront` row (`the-census-drops-what-a-curved-pair-could-not-read-past-a-found-meeting`), and the body stays undecided by the end in the gap. The row asserts what the table does not promise, and a new seed each run makes it a coming main-red.

**MINOR-2. "The chain now leaves nothing undecided past the screen" with no distance in the band is false.** DEMONSTRATED (`probe_mouths`, `probe_mouth_detail`).
- Two sides opening at 60° to 90° from corners just over Kε apart: each corner is in the band of the other's *line*, neither is of its *segment*, and `EdgesBeside` does not show.
- Example: 85°, corners 13.55ε apart. Main says apart, the head says undecided. By my estimate the widest is about √2·Kε.
- The test hides it: `in_the_gap` accepts distances up to `1.5 * K * eps` (`segment_fuzz.rs:480`), and its doc says "or beside it" with no reason.
- **No body changes.** On main the three detailed bodies already refuse, on `CarrierRead::Gap` and `VertexFace`. So correct the sentence and the test's doc; the code need not change.

## NOTE

- **N1.** Over `Interval` at ε 1e-12, 900 m out, 3 of 1,500 pairs read `Apart` in some orders and `Cross` in others, with an end at 0.97 to 0.997ε. `run_on_curve` returns `false` for *undecided* as for *off*, and "not joined" then lets the crossing stand. C5's end rule for a span against a surface says a root whose place turns on such a run escalates. The PR does not say that the curve pair departs from it. DEMONSTRATED.
- **N2.** Once both ends of a line's run are decided meetings, the greater of the two offsets is within the zero up to rounding. So for two lines the reading is nearly always "yes", and the gate of MAJOR-1 is what says no. That is why the last two mutants survive.

## Claims

1. **Holds for the chain.** 9,000 pairs, eight orders each (both orders, each edge reversed), against exact integer arithmetic: 0 wrong crossings, 0 missed. Lengths 30ε to 500 m, up to 900 m out, angles from just past the screen to 90°, both scalars.
2. **Holds.** 0 crossings lost with no end within ε of the other *segment*. The proof is sound: where the end is near only the line, the other edge's own end lies on the stretch between, within ε. `line_segments_meet` (the loft's caller) reads the ends first. `edges_meet` and the touch analysis have no pass 2 beside them, by inspection. `edge_gap` lost only a comment. Point-in-solid still uses `ee_lines_closest`.
3. **Holds, in three dimensions.** The distance to a line is convex along the edge, with its least at the closest point. Ends Positive with a least of Zero puts that point inside, skew or not.
4. **Holds, with a correction to the framing.** No rounding is charged to the unit direction. It is argued to be a share `u·|p|/(Kε)` of the distance, which I checked by hand and by claim 1's draws.
5. **Fails**: MAJOR-1, and N1 at the band's edge.
6. **Holds for the chain**: no definite disagreement in any order. The table disagrees only as in N1. The two paths do differ on one pair where MAJOR-1 bites.
7. **No body found in either direction**, main's chain against the head's: 900 random flank outlines, 288 truncated wedges and 576 necks (four turns each), and 600 coplanar-top pairs. No outline that crosses itself passed `finish`. On one plane record, 5 top pairs moved from "share interior" to "apart", none with an inradius over 5ε. I did not re-count the PR's 1,028 and 74.
8. The re-stated rows say what the kernel should do. The straddles' cover is replaced, except as in MAJOR-2.
9. **Fails for the table**: `turn` is no quotient, but the sine still decides (MAJOR-1). The filed CHARTTAIL row and the ONEROUND note look right; I did not re-measure them.
10. **Partly**: MAJOR-2.

**Deviation from ratified text:** none in the chain, which now agrees with C5's end rule. The table's departure in N1 is not disclosed.

## Ratings

- **Idiom and structure: 4.** One reader-door question, typed `Crossing`, and `nearest_to_line` now shared with `overlap_gap`.
- **Quality of the tests: 2.** The exact oracle is good, but no edge is reversed, no pair is over 1 m, one row is flaky, and two arms can be deleted unseen.
- **Honesty of docs and comments: 3.** The PR lists what it did not check and what it left. But three statements generalise past the range that was drawn.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q7. **S1 and S2 matter most.**

- **S1** (sure, Q1/Q7). `carrier_distance.rs:1064` and `:1083` decide a pure sine under `Margin::of`, which claims metres. The dimension audit exists to catch this, and it marks the sibling `ee_parallel` "FIXED (was bare sine)". The conic arm keeps the same shape, so it is worth the same question.
- **S2** (sure, Q3). `1.5 * K * eps` in `in_the_gap` is a tolerance that hides a finding, with no reason beside it. `slack` is explained; this is not.
- **S3** (sure, Q5). `EndRunRead::Plane`'s doc (`:77`) still says "The run's points span a plane". For two lines it now decides whether they turn, and no plane is named.
- **S4** (likely, Q1). The chain and the table now hold the same end rule in two forms, and they disagree in MAJOR-1. The `onecopy` rows on merging the two readers are where this belongs.
- **S5** (likely, Q2). `crossing_run`'s doc is longer than its body. Its last paragraph, on levering, is a proof that no test covers and that a reader cannot check quickly.
- **S6** (unsure, Q4). `docs/K-REPORT.md:3389` still cites `census::enclosure_reading`, which is gone. It may be a dated record and fine.
- **S7** (unsure, Q7). The held findings carry up to six escalations of one pair to the user, all saying nearly the same thing.
- **S8** (unsure, Q7). `Err(held)` is never empty only by an argument nobody wrote down.

## Executed

- The oracle, long T contacts, mouths, and the body probes above.
- Eight variants chosen by an environment variable: seven mutants, and the gate removed.
- 60 runs of the new fuzz row at effort 1 and three at effort 20.

One hosted probe run completed and I did not read it. Another never left the queue, and I cancelled it. My target directory is deleted, and the checkout is back on the frozen head.

## Not checked

- Integration tests, `sweep`, `editor-core`, clippy and the gates.
- Whole bodies at ε other than 1e-9, or at `Interval`.
- Swept bodies and Booleans that would show MAJOR-1 downstream. The Boolean calls `curve_pair::meet` directly (`reduce.rs`, `slit.rs`), so it may reach there.
- The PR's before columns and its ray measurement.

I saw nothing of the other reviewer's.

