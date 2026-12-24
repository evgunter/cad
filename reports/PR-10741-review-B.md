# Review of PR 10741, reviewer `b` — head `9081f867`, diff `60511be65d...9081f867c5`

**Verdict: APPROVE-WITH-FIXES.** I found no wrong side, no valid body refused and no invalid body passed. The fixes are in the tests and the tracker: one pin in the body is vacuous (m1), the `Over` table has no row in `topo` (m2), and the hosted gate ran nothing on this head (m3).

Isolation held: I read no other review's branch and no PR comment (the PR has none). Probes: `lever/corner-side-2-review-b` (`3c96e6cc`), pushed from the head.

## What I ran
- **Corner oracle** (`crates/geom-brep/tests/corner_side_2_review_b.rs`): lines, circles, ellipses in one plane, either bend, stored from either end, 1e-3 to 1e3 m, tangent spread 0 and 1e-9 to 3 rad, each corner read three ways (itself, the rest of the turn, the opposite normal), against an order read off the edges' own polar positions. Four seeds at effort 15: 49,092 answers, none wrong, none refused (about 3% of cases skipped as in-band by my oracle). Two more seeds at effort 4: 6,471 answers, none wrong.
- **Closed circles that kiss at a vertex**: a disc's half-turn corner against both ends of a tangent circle, ratios 0.01 to 100, inside and outside, three sizes, both normals. All right.
- **Bodies** (`crates/sweep/tests/corner_side_2_review_b_bodies.rs`): slot, keyhole, crescent, egg of four tangent arcs, S wall, fillets meeting at a vertex (equal and unequal), kissing discs inside/outside/larger in one-arc and two-arc form. 22 bodies and 18 pairs × 6 ops at two sizes, then 7 results cut 5 ways through their kiss. 694 lines per run, on head and merge base, at ε 1e-9, 1e-6, 1e-12. Plus a rod lying on a block with its end flush (42 ops).
- **Twelve planted faults**, switched by an env var in one build; and `corner_holds` instrumented to log every `Over`.

## Findings

**m1. MINOR — the osculating pinch's `Budget` pin is always true.** `crates/topo/src/validate.rs:20484`, `pinched_curves::an_osculating_circle_along_an_ellipse_is_a_valid_pinch`: at a zero under 1e-10 it asserts `words.iter().all(PinchCornerUnread && Budget)`, which holds for an empty list. DEMONSTRATED: with `Err(_) if tie_refused` (`validate.rs:10652`) widened to swallow every pinch refusal, the row passes at `CAD_TOLERANCE_EPS=1e-12`, and all 4,662 fast lib rows of `topo` pass at 1e-9. So "The row pins both" is false for the refusal, and no fast lib row goes red if the pinch stops reporting a corner it could not read.

**m2. MINOR — no row in `topo`'s lib holds the `Over` table.** DEMONSTRATED by five mutants, each passing 4,662 of 4,662 fast lib rows: `runs_into` Over → false (`sectors.rs:2577`); `sector_overlap`'s rung without Over (`:2676`); `meets` Over → false (`star/corner.rs:141`); `fate.rs:656` Over → out; `slit.rs:4284` Over → out. Instrumented, no test of that set receives `Holds::Over` at all. Ordinary bodies do: 432 on the rod, 3,438 on the tangent bodies, every one in `sector_overlap`. Flipping that arm changed none of the rod's 42 outcomes, so I could not show a wrong act either. Not run under these mutants: `topo/tests/all.rs`, `sweep`.

**m3. MINOR — the hosted gate ran nothing on the frozen head.** The PR is a draft: `gate ok` is success with lint, test and slow-set all `skipped`. The fast-set evidence is the body's local run at `dd2389d9`; the head differs from it in `on_faces.rs`, `.config/nextest.toml` and `topo/tests/recourse_roster.rs` (I checked the stat), as the body says.

**m4. MINOR — three places still cite what was deleted** (BY-INSPECTION, grep on the head):
- `work/censusread/a-census-overlap-corner-reads-a-tied-corner-at-first-order.md:18,33,38`, open: asks to hand `wedge_holds_tied` the pair readings. The function is gone and that cone reads `corner_holds`.
- `work/boxfinish/a-third-side-at-a-corners-own-point-is-read-across-that-points-distance-from-itself.md:16`, open: `WedgeSide::of_one_corner`.
- `docs/K-REPORT.md:4098`: `EdgeReach::placed_at`, in the present tense.
No code use of any deleted name remains.

**n1. NOTE — `corner-far-wide` has no pose, and neither does `most`'s refusal.** A `Far` turn's sign is read only in `most` (`corner.rs`), reached only when two turns are `Near`. Two near pairs put the third within 120°, and within 60° when they disagree, so the `short` guard and `most`'s `None` arm never fire on consistent turns. My mutant making `most` never refuse survives the 104 `claim::`/`sector_shape::` rows and all my reads. So "Where the directions do not settle three edges it refuses (`Unread::Direction`)" names a refusal I could not reach.

**n2. NOTE — `apart` without its halving survives the author's 104 rows** and is caught by my kissing-discs row (a whole circle's end chord is zero). The whole-crate run of that mutant did not finish.

**n3. NOTE — a body with a kiss still cannot be cut.** For the crescents with a cusp and the rings (kiss, kiss2, ring, ring2), the merge base refused all 240 ops in band (`Corner(Straight)`). The head refuses 228 of them otherwise and answers 12:
- 144 `CrossingsAlongAContactLine`, 48 `Coincidence(Sectors)` at margin exactly 0.0, 24 `Coincidence(CornerBound)`, 12 `FallbackExtentUnsupported`.
- 12 answered (`ring2 × floor`, both sizes), volumes right.
Identical at all three ε, so the in-band ones are in band at every ε. No regression.

**n4. NOTE — time.** The slowest planar conic corner took 0.019 s unoptimised over 6,471 reads. I did not time the oblique cuts on a cylinder (the 0.3 s claim).

## Claims
1. **Held** for lines, circles, ellipses in a plane (the oracle, the kissing circles). Not tested: splines, curved faces, `Over`, `OneBound`.
2. **Held** by the fuzz and by inspection; no sweep aimed at the last bits of 60°. Each pair's near/far is one cosine test, and an inconsistent triple refuses.
3. **Held in part**: all 454 first-level outcomes identical to the merge base at three ε. Read by inspection: the pinch, `meets`, `runs_into`, `sector_overlap`. Not read one by one: `section_cones`, the census, `fate`, `slit`.
4. **Not broken, and not held by the suite** (m2).
5. **Not tested** beyond every profile finishing at three ε and two sizes; `close_shape` read.
6. **Not tested.**
7. **Not tested.**
8. **Held by derivation**, not run. With `s = min(chord, 1/κ)` taken as the arc length of a sub-run: chords lie within `κs/2` of the tangent, the end chord is at least `s(1 − (κs)²/24)`, so the end stands `s·sin(θ − x)` off, or `s` past a right angle. `x ≤ 1` and `θ ≥ 1.047`, so `θ − x > 0` at the limit.
9. **Held on my probes**: nothing valid went to refused, and the 12 new answers are right.
10. **Partly.** The refusal list was not audited. Two names do not say what is true: `Unread::Direction` for a corner whose bounds stand over each other (`corner.rs`, the `across` arm), and n3's margin 0.0. Time: n4.
11. **Broken in the tracker and one doc** (m4); held in code.
12. **Not tested.**
13. **Broken for the osculating pinch** (m1). Other changed rows not audited.
14. Of my twelve: the author's `geom-brep` rows catch 4 of 6 (near-first, one-near-mid, no-flip, apart-no-bend); `topo`'s fast lib rows catch 0 of 6. Of the four uncaught: n1 says why `corner-far-wide` has none; the other three not tried.
15. m3. Counts not rerun, as asked.

## Deviations from the specification
- The two the body reports stand as described; both have items.
- Not reported, BY-INSPECTION, unsure: `Corner::holds_direction` (`star/corner.rs:100`) gives a bare direction a straight run as long as the longer bound. The spec gives a direction between two extents the segment joining their far points, or what the verdict is used over. The census and three sites in `fate` read through it.

## Scope and ergonomics
- `corner_holds` is easy to drive: `EdgeRun` has public fields, and it never refused a planar conic corner.
- It returns at the first bound an edge is along or over, so an edge over both reports `First`.
- Every ordinary tangent profile finishes on both heads. A union of bodies touching along a line builds and fails tier 3′ in the judge (`OK BAD t3p=false`) on both heads.
- What a user gains on bodies is small on my probes: one pair of 35 second-level pairs now answers.

## Rubric
- **Idiom and structure: 4.** One reading replaces seven, and 1,054 net lines go; the corner logic is 175 lines I could check by hand.
- **Test quality: 3.** The geom-brep rows caught 4 of my 6 faults; topo's caught none of 6, and one pin is vacuous.
- **Doc and comment honesty: 3.** The body's table of `Over` and "pins both" claim more than any row holds; the module docs match the code.

## Style
Exercised: Q1, Q2 (the grep, no hit in the diff), Q3, Q4, Q5, Q6, Q7; Q8 only for `corner.rs`, `star/corner.rs`, `close_shape`. The three that matter most are marked ★.

- ★ **Q3, sure.** `validate.rs:20484`: m1. Class: `.all` over a list of findings. It is the only one in the diff.
- ★ **Q3, sure.** `sectors.rs:2577,2676`, `star/corner.rs:141`, `fate.rs:656`, `slit.rs:4284`: five arms no test reaches (m2). `fate.rs:654`'s comment defends an arm with zero events.
- ★ **Q3, sure.** `claim/corner/rows.rs`, `the_order_read_is_the_edges_order`: a varying-seed search with two floors (`answered * 2 > scaled(60)`, `near > 0`), which §8 says not to mix. It is also in the slow list, so the corner's only oracle is outside the gate's fast set.
- **Q3, unsure.** Same file, `an_edge_in_band_of_a_bound_is_refused`: accepts `Err(InBand) | Ok(Along(_))`, two outcomes a reader acts on oppositely.
- **Q1, likely.** `Holds::OneBound` and `Unread::OneBound` are one fact twice. `edge_side` never returns the second; `sectors.rs:2580,2665` and `star/corner.rs:143` translate, while `fate.rs:652`, `validate.rs:10651` and `section_cones.rs:180` take the answer.
- **Q1, likely.** Two ways to state a corner: `Corner { from, to }`, and a bare `[out, back]` / `[leaving, arriving]` array at `validate.rs:10643` and `section_cones.rs:178`, its order kept by convention. `star/corner.rs:1-5` says all of them read `Corner`.
- **Q1, unsure.** The 60° seam is read from two sources in `sector_shape.rs:690`: `leave_apart(own, next)` on the caller's directions, then `edge_side`'s own cosine from the carriers. If they differ in the last bit, `close_shape` refuses `Unread::Direction` on a corner at 60°. Look also at any caller that gates on `leave_apart` before `edge_side`.
- **Q5, likely.** `Unread::Direction` (`edge.rs`) means a cusp, three directions unordered, bounds over each other (`corner.rs`), and `Over | Apart` between two edges of one face (`sector_shape.rs`, `close_shape`).
- **Q7, likely.** `corner.rs`, `turn`: recomputes the headings and cosine that `edge_side` computed and dropped with `EdgeSide::Apart`.
- **Q7, likely.** `corner_shape` still takes `arm`, calls `sector_arm(arm, band)?` on the close path, and levers a cosine in the `Together` arm only to build a refusal.
- **Q7, unsure.** `edge.rs`, `SHARES = 1 << 50`, "a metre's share is far under any band": on a kilometre's run a share is 0.9e-12 m, the zero at ε 1e-12, and on a 2π span shares are about six floats apart.
- **Q4, sure.** m4, and `work/lever/the-sector-machinerys-defects-found-while-weighing-what-a-bound-holds.md:53` ("two implementations of one question: still standing").
- **Q6, likely.** The fall-through table (796 → 84), "0.3 s" and "about 49,000 outcomes" are measurements with nothing that goes red when they move. I did not look for a register in `nightly.yml`.
- **Q6, sure.** Both disclosed deviations are scheduled.

## Probes I would keep
- `a_discs_corner_holds_a_smaller_kissing_circle`: fast, and catches a fault the author's rows miss.
- `a_corner_of_conics_reads_as_its_edges_stand` and `a_pair_of_conics_reads_the_other_side_the_other_way`: about 2.8 s together, so for the slow list.
- The two `sweep` tests are comparisons between heads, `#[ignore]`d with their commands; drop them once read. Worth turning into a real row: the rod on a block, the one body I found where `Over` reaches a reader.
