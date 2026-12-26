# Review: PR 11332 at frozen head 3783159db84

Sent early at the orchestrator's request. My last batch is still running, and I have named it in "Not done". The verdict does not depend on it.

## Verdict: APPROVE-WITH-FIXES

There is no MAJOR. The algebra is right, and no torn body got through any door I tried. Two cheap MINORs concern the rule itself. The rest are prose, message and tracker.

## Findings

**1. MINOR, DEMONSTRATED. At `f64` the share is not a bound once the weight products leave `f64`'s range** (`pcurve_cache.rs`, `sides_apart`, 11018 ff.; `b_j·a_k` and `a_j·b_k`). The constructor takes any positive finite weight.
- **Too small.** I scaled the barrel's weights by 1.7e-162 and put the last column's middle weight up 1.3 times. The sides part by 3.2e-2 m, the bound reads 0, and `spline_net_closes` answers **true**. With a factor of 1.0001 (1.2e-5 m apart) the bound already reads 0 at a scale of 1e-160.
- **What stops the body.** Such a body is refused today only by `VolumeUncomputable` ("a rational patch enclosure refused"), not by the seam. An equal-weight barrel at 1e-161 finishes.
- **Too small or too large the other way.** At 1e-163, 1e-200, 1e155 and 1e200 the bound is poison, so a last column in exact proportion (times 3) reads **open**. That was measured on the net; I did not build the body.
- **Mend.** Use ratios: `r_j = b_j / a_j`, share `|r_j − r_k| / (r_j + r_k) · |P_j − P_k|`. It is the same number, and scaling a side's weights cancels. I have not compiled it.

**2. MINOR, DEMONSTRATED. Walls whose sides are one curve well within ε are newly refused, as a decided miss.** The bound overstates the distance by about 2.5 to 4.5 times on a barrel. Walls whose true gap is 0.31 to 0.39 ε have a bound of 1.005 to 1.67 ε, and give `LoopDiscontinuity`.
- Each of these finishes when only the points are compared, and so does the same wall unperturbed. I saw it at ε 1e-9, 1e-6 and 1.37e-12.
- The PR body's "Not done" covers a share in band. It does not say that the true distance can be a third of ε.
- It takes last-row weights a few ε out of proportion, and I found no builder that makes them (claim 3). So it can be disclosed on `chart-u-period-folds-…` and need not be mended here.

**3. MINOR, BY-INSPECTION. The new comment in `dihedral_side.rs` (~1061) is false.** It says that `spline_net_closes` "asks the whole of the two rows where this asks one station".
- The closure just below it folds over every control point of both rows, and takes the larger of that and the station's gap. The doc of `creases_near` in the same file says that this one "read[s] the whole boundary rows".
- The real difference is that this one reads the points of the whole rows, and the weights at the station alone.
- So on a net torn by its weights, a station near a rim, where the sides meet, still reads "closed" while the net is open. I found no body on which that matters.

**4. MINOR, BY-INSPECTION. The refusal names the seam at rest only.** `PcurveMintError::LoopDiscontinuity`'s own `Display` (`topo/src/pcurves/mint.rs:360`) is what a native builder gets for a torn wall from `mint_pcurves`. It still says "does not meet its predecessor's in its face's chart … drop the face's rows … repair the face's boundary". Neither step answers a torn surface.

**5. NOTE, DEMONSTRATED. "The file is damaged" is also said of a file whose sides part within ε.** A sound 1 mm-scale barrel had its last column's weights times √2. With every weight in its file rounded to 6 digits, the gap is 0.77 ε and the bound 2.65 ε. It imported by points alone; now it is refused as damaged. This is the in-band fold again, with a stronger sentence on it.

**6. NOTE, BY-INSPECTION. The P0's row is not closed.** `work/scalar/a-wall-torn-…md` is still `status: open`. Its body still says of the rule, in the present tense, that it "does not compare weights, and its doc says so". The PR's own "Done when" is met.

## Claims

**1. No torn wall gets in: HELD on what I tried, apart from the tiny weights of finding 1.**
- **Direct construction.** 44 random torn one-face barrels with a true gap over ε, and all 44 were refused. They were torn by one weight, by several, at the rims' rows, by points alone, and by weights and points together, on the first or the last column. The net was refined or raised in `v`, closed in `u` or `v`, with the seam stated on either side. 42 ran at ε 1e-9, one at 1e-6 and one at 1.37e-12.
- **What holds the seam's second use.** I tore each body under its stored rows, by 3 and by 1.0001, in both channels:

| Body | Tier 3 | Rows minted again | Points alone |
|---|---|---|---|
| one edge used twice | `LoopDiscontinuity` | refused | **`Ok`**, the P0 |
| a face lying across the seam | `LoopDiscontinuity` | refused | refused, only as `VolumeUncomputable` |
| a face split along the seam, edge stated on the first side | `LoopDiscontinuity` | refused | refused, only as `VolumeUncomputable` |
| the same, stated on the last side | `StatedImageMissed` | `ResidualExceeded` | refused |

- **Transform.** A torn body moved by `transform_rigid` or `mirror_body` is refused at the finish. There is no scaling door.
- **Boolean.** By type: `union` and `subtract` take a `FinishedBody`.
- **Saved document.** By inspection: neither `topo`, `geom` nor `geom-brep` serialises a body.
- **STEP.** Torn files with a last-column middle weight of 1.2 and 2.6 in place of 2 are refused.
- **Not tried:** a net closed in both channels as a body.

**2. The bound is a bound: HELD, apart from finding 1.**
- By hand: antisymmetrising the double sum gives the stated numerator and symmetrising gives the denominator. The mediant step needs only positive weights, and the first bullet is a convex mean.
- In exact rationals: 400 nets of degree 1 to 7 with repeated knots, none past the bound, the tightest at 0.986 of it.
- In Rust: 6,000 readings of degree 1 to 9, repeated interior knots, weights up to about 1,600 times apart, and sides near closing by luck. None was past the bound at `f64` or at `Interval`, and the largest ratio was 0.997. The interval's upper end always held the `f64` value, so `max` and `abs` are right over enclosures.

**3. No sound body newly refused: HELD but for finding 2.**
- **Builders, by reading.** I looked for production code that stores the two rows' weights apart and found none. The skin writes a constant-weight lane as the one stored number, `loft::sub_arc_walls` and STEP's knot split copy rows, and the offset's fit has weight 1 throughout. Where the weights are equal the early return leaves the old reading unchanged. The lane's count over `sweep` and `editor-core` should still be finished as the check on this.
- **Knot algebra, measured.** 300 posed rational nets under refine, raise and reverse in `u` and `v`. Rows that start equal stay bit-equal; rows in proportion drift by at most 4.4e-16. None is newly open.
- **Poses and files at ε 1e-9.** 15 posed walls and about 57 file reads: exact, weights at 6, 9, 12 and 15 digits, and every number at 9 and 15. There was one new refusal, finding 5.
- **At ε 1.37e-12.** One new refusal: a wall in proportion with 6-digit weights, whose sides then really part by 1.2e5 ε. It is a correct refusal.
- **Why files are mostly safe.** Equal rows print the same digits. Only a last column in proportion to the first can be pulled apart by rounding.
- **Kilometre scale: not settled.** Every wall I posed there was refused under either rule. Where I read the reason (ε 1.37e-12) it was `OutsideSessionBox`.

**4. `closes` and `opens` both false: HELD.** Measured: a torn net answers false to both.
- `carrier_image::across_seam` stops at the side.
- `chart_escape` counts the escape.
- `chart_cover` and `laps` give no lap.
- `mint` gives no period.
- `chart_region`, `census` and `merge_faces` take their careful side.
- The one reader that skips a check is the volume lane: `past_the_seams` answers 0, and `trim_in_cover` then reads the net's extension. The PR body says so, the certificate stands before it, and that lane takes finished bodies.

**5. Every private closing test is gone: HELD.** I searched by the data: first and last row indices, `boundary_iso_*`, and evaluation at both domain ends. Only `dihedral_side` (finding 3) and `creases_near`, which asks at a foot, remain. `mesh` goes through `chart_over`, and the exporter writes `.U.`.

**6. The changed rows lost nothing: HELD, by inspection.** The new jump row holds the same thing on a net that closes, 0.3 of the band apart. Its `reach < 0.5 · jump` would go red if the two sides were measured between. `chart_over`'s "differ in weight" row fills the whole last row, so it still closes.

**7. The refusal: PARTLY.** The torn file's message names the seam, and its advice fits a real tear. See findings 4 and 5.

## Mutants, on my 6,000-reading generator

| Mutant | Readings past the bound |
|---|---|
| share left out, which is also the early return taken always | 3,042 |
| pairs cut to neighbours | 18 |
| one side's weights alone | 104 |
| last pair in place of the greatest | 1,922 |
| greater of gap and share, not their sum | 24 |

The neighbours mutant is rarely caught (13 of 400 in the exact run), and the PR's bound row has degree 2 only. Whether that row goes red under it is in the batch still running.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7.

- **Q2/Q4, sure, matters most:** the `dihedral_side` comment (finding 3). It reconciles two spellings of one rule, and says the wrong difference.
- **Q1, sure:** `the_sides_bound_holds_their_distance_as_curves` writes its own xorshift generator. `test_utils::fuzz::pinned` is the crate's one generator, logs its seed and can be re-seeded.
- **Q3, likely:** that row covers degree 2, weights at most 51 times apart, and `f64` alone, while the function is generic. No row reads `sides_apart` at an enclosure.
- **Q7, unsure:** `sides_apart` returns one length per control point, each its own gap plus the one greatest share. The entries look like local readings and only their maximum means anything.
- **Q7, unsure:** `spline_net_opens` reads `side_gaps` where `spline_net_closes` reads `sides_apart`. The pair now asks two different questions under twin names. The doc says so; the names do not.
- **Q5, likely:** `cover.rs`'s doc on `a_weighted_wall_whose_knots_round_refuses` runs a line far past the width, and "where its seam's two rows are one curve under other weights" takes two readings.
- **PR body, sure:** clear and candid on what was not run. "What holds the seam's second use" is said twice, in the readers' list and in its own paragraph.

## What I executed

- Exact-rational and Rust generators for the bound, the net-level weight extremes, torn and near-band bodies, the four seam holders above, transforms, STEP digits, and knot algebra.
- Scratch only, in `/tmp/claude-0/s/551353164796/scratchpad/seam-review/`: `zz_probe.rs`, `probes.patch`, `b.py`, and logs `o_*`, `q_*`, `r1.log`.

## Not done

- **Still running when this was sent:** `run6.sh`, under the build slot. It is finishing the sound poses at three ε (`q_p5_*`) and then runs the PR's own rows under seven mutants (`mut.log`, one block per mutant). It ends by itself.
- **So I have not run the PR's own rows**, plain or under mutants.
- **No branch pushed.** `row_bound.rs` in the scratch directory is a draft bound row: degree 1 to 9, repeated knots, weights about 1,000 times apart, and an enclosure. It has **not been compiled**. The split-face body of claim 1 is worth a row too; the PR pins only the edge used twice.
- The worktree still holds my uncommitted probe edits (`probes.patch` is the same diff, without the untracked `zz_probe.rs`). Discard them before using it for anything else.
- `debug/incremental` is deleted, and my later builds are set to `CARGO_INCREMENTAL=0`.

## Deviations

- **Disclosed:** the in-band fold to "open", already tracked. It should also carry finding 2's window and finding 5's sentence.
- **Silent:** the mint's own message (finding 4) and the out-of-range weights (finding 1). Finding 1's mend is small enough for this PR; finding 4 can go here or on a row of its own.

## Added by the orchestrator, 19:30Z: the batch that was still running

The PR's own rows on 3783159db84, debug, default ε, by the reviewer's switches:

| Mutant | `geom-brep` rows | `topo` rows | the torn-wall files (`topo`, `step-import`) |
|---|---|---|---|
| none | 41 pass | 19 pass | 3 and 1 pass |
| 1, share left out | 3 red | pass | 2 and 1 red |
| 2, pairs cut to neighbours | the bound's row is red | pass | not read |
| 3, one side's weights alone | the bound's row is red | pass | not read |

So the bound's row as it stands does catch the neighbours. The last pair in place of the
greatest, the greater of gap and share, and the seventh switch had not ended.
