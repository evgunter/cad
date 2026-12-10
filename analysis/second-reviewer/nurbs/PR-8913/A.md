# Review of PR #8913 (`nurbs/rect-jet-quotient`), frozen head `029a4549983b`

## Verdict: APPROVE-WITH-FIXES

No soundness defect found, by inspection or by two hosted containment probes that passed. The fixes are small: one MINOR on how the meet handles a miss, and notes on what was not measured on this head.

One probe is **still running** as I hand back: run 48633524782, the slow-set entries of `topo` and `sweep` on this head. It had been in its test step for about an hour. Its result is not in this report; read it before merging.

## Claims

**1. The ratio-hull reading contains S_d over the meet: holds** (sure on the argument, likely on the pre-existing `geom_core` machinery I read but did not re-derive line by line).
- The convex-combination argument is checked where it matters: `certainly_positive(q.denom())` tests the cut `b_k` themselves, not the control weights. That is stricter than SSI's `CellNet`, which guards the control weights only.
- The cut is `[a.lo, b.hi]` of two point brackets that `clip_to_span` already clamped into `[s0, s1]`. `split_restrict` uses an interval ratio clamped to `[0, 1]` and refuses a cut outside its span.
- The derivative is taken over the whole cell, so the cut is a pure reparametrisation and ratios keep their scale.
- Control layout (`win.row(i) + j`, `nv = q + 1`) matches `read_net`.
- Stand-downs: non-point span knots return `None`; an uncertified or NaI ratio poisons `enclosure_hull` (minimum decoration, NaI first) and fails `is_certified()`; an unbounded hull fails the finiteness reads; a refused cut is uncertified.
- DEMONSTRATED by probe run 48627895916 (14 of 15 green; the red was my own fixture, below): `review_probe_dense_containment_of_the_slopes`, 360 patches × 8 rectangles × 169 samples, degree 1–5, weights down to 1e-6, no miss.
- DEMONSTRATED by probe run 48628835499 (green): `review_probe_wide_controls_enclose_every_selection`, wide control points (and wide weights on half the rational draws, lifted by `map_scalar`) over point knots; four point selections of each net sampled 7×7 all meet the wide net's `rect_jet`.

**2. The meet is sound in every case: holds, with one MINOR.**
- `clip_to` returns `a` unchanged when `a` is NaI or empty or the meet is empty; otherwise it returns the intersection capped at `a`'s decoration. `b` is certified and finite by `quotient_slopes`' exit check.
- Not a dodge of `certification-doors` (likely): that gate keeps `Real` out of files that import the certification doors. `nurbs.rs` is an evaluation file, asks `is_certified()` by name on the new hull, and the census counts every read.

**3. Other readers: holds.**
- Every `rect_jet` reader is in `topo::injective` (plus `demos/tour/tests/wall_jets.rs`). The result is never wider than before, so no verdict can flip unsoundly.
- DEMONSTRATED for the tour: probe run 48630904981, the demos tour suite at the `ci` profile on this head, 98 of 98 pass. The PR's own CI skips the demos jobs, because they run only when `demos/` is touched.
- The topo re-fixture is honest (likely). The row's claim is that the iso net reads a plane zero where the centred form cannot. On the axis-aligned wall the centred form now can, so the witness moved to a wall where `y` and `z` are hulled apart. The assertion `!is_zero(first_order)` is kept.

**4. Census re-pin: counts right, dispositions adequate.**
- I counted 12 new reads: 8 in the `cut` closure, 2 finiteness reads, 2 in `meet_vec`. That gives 22 reads, 10 asking, and CI's observed row is `(22, 10)`.

**5. Pin, mutant, measurements: confirmed, with caveats.**
- Mutant run 48609474472 is red on the pin with the quoted message (0.0650 against 0.0293).
- The gate-log artifacts confirm the spring: run 48609393230 `Refused Budget Pairs` at 53.132 s; run 48609443697 `Embedded` at 72.758 s.
- My sweep (`rational_slope|rational_mixed`, `restrict_derivative`, `homogeneous_about|dehomogenize`) found the same two siblings the P3 row names. The mesh and patch-bound rational bounds already use the coefficient-ratio form.
- `work.py lint` passes.

**CI on the head.** The only red is the endpoint census's `crates/topo/src/injective.rs` row, observed `(348, 123)` against pinned `(346, 123)`. I diffed the two tables from the slow-set job log; no other row differs. `gate ok` is red only through that job. Lint, kernel tests, closure (11,957 passed), corrupt input and mesh budget are green.

## Findings

**MINOR 1 — a disjoint meet is swallowed.** `crates/geom/src/surfaces/nurbs.rs:1848-1850` and `meet_vec`, about `:1941-1944`. BY-INSPECTION, likely.
- On a miss `clip_to` returns the old reading unchanged.
- The certification lane's own meet (`Certification::meet`, `crates/geom-core/src/interval/certification.rs:157-169`) refuses on an empty meet, because two sound enclosures cannot be disjoint.
- Failure scenario: a later change to `cell_first_quotients` or `cut_pieces` yields a hull disjoint from the truth on some cells. `rect_jet` silently answers the old reading there and every containment row stays green.
- The same substitution keeps `a`'s decoration where the door's meet takes the weaker of the two. That is harmless today, since `b` is certified.

**NOTE 2 — the measurements predate the frozen head.**
- The spring runs (branch head `016569c2e1`) and the mutant branch use the `Certification::meet` version of `meet_vec`. The `clip_to` commit `dc32428843` came after.
- Endpoints agree when the readings meet, so I expect the same outcome (likely), but `Embedded` was not re-measured on `029a454`.
- The topo probe 48618973361 ran on `c33c14c183`, which differs from the head only in a work file.

**NOTE 3 — nothing pins the spring's `Embedded`.**
- `the_round_coils_own_quadrature_is_the_pinned_oracle` passes in both the before and after runs.
- The PR title's "(the tour spring embeds)" rests on a measurement with no guard.
- The spring row stays `parked` with `blocked_on` the narrow-sector row, while its new text says that cut "is no longer needed for the spring to pass". Row state and content disagree.

**NOTE 4 — slow-set dependents are unverified on this PR's CI.**
- The author's filter `test(/certified_endpoint_census|injective|embed|monotone/)` does not match `self_intersection_proves_injectivity::*` ("injectivity" does not contain "injective"). It also ran only `topo` and `geom-core`, so `sweep`'s 1,286 slow rows were not run.
- A row that pins a refusal or a looseness witness could go red on the nightly, as this PR's own topo row did. That is what run 48633524782 is checking.

**NOTE 5 — the census note's argument for the knot reads is thin.** `crates/geom-core/tests/certified_endpoint_census.rs:772-777`. BY-INSPECTION, unsure.
- The 6 knot reads and 2 meet ends count as "asking" only because `is_certified()` sits in the same function, where it guards the ratio hull, not the knots.
- "Take a cut only where both span knots are points" does not say why an uncertified point knot (reachable through `map_scalar`) is safe.
- I believe it is safe: the knot's decoration flows through the derivative scale into every `a_k`, so the hull fails `is_certified()`. The note does not say so.

**NOTE 6 — the cost figure is for one shape.**
- The +37% was measured on biquadratic cells. The whole-cell `N_d` and `W²` are re-formed on every `rect_jet` call; the memo is keyed by rectangle, not by cell.
- The products are at bidegree `(2p, 2q)`, so higher degrees will cost more (unsure by how much).
- On my tour run the spring test took 50.2 s without the instrument, against 47.0 s per ask in the spring row's own table. The end-to-end cost looks modest.

## Style

Questions exercised: Q1 (prose and constants greps over the touched area, plus SSI's reader), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: I read `surfaces/nurbs.rs` 1640–2015 and the new test, not the whole 2,343-line file, and not `injective.rs` (52k lines).

- **Q1, a second spelling of an existing reader** (likely). `quotient_slopes` (`nurbs.rs:1877-1934`) re-spells SSI's `CellNet::of_spans` / `cut` / `ratios` / `derivative_box` (`crates/geom-brep/src/ssi/enclose.rs:1690-1795`): gather the block, form the first quotients, cut, hull the ratios. `QuotientPiece::coordinate_range` (`derivative.rs:375`) is a third near-spelling. The two readers differ on the positivity guard and on caching the whole-cell form. The shared part has no home in `geom_core`. I would also look at `inside(span, w)` in SSI against the `cut` closure here.
- **Q1, `meet_vec` is a second meet** (sure). It differs from `Certification::meet` on refusal and decoration (MINOR 1). The first push used the door; the gate's red produced the copy.
- **Q1/Q7, parallel knobs** (likely). `RECT_JET_PIECE_SPLITS = 1` beside SSI's `BLOCK_PIECE_SPLITS`, never varied, with a loop over pieces that always sees one. Its doc says "how many pieces" where the value is rounded down to a power of two.
- **Q2, an invariant held by a comment** (sure). `meet_vec`'s doc says "`b` is certified and finite ([`quotient_slopes`])". Nothing at `meet_vec` enforces it, and its two endpoint reads are dispositioned on that sentence.
- **Q4/Q5, "the one home" is no longer one** (likely). `crates/geom/src/net.rs:13-18` and `:311` call `rational_slope` / `rational_mixed` "the one home of a rational net's derivatives over a cell". The surface's first order now has a second reading in `surfaces/nurbs.rs`. The doc rotted; the code is right.
- **Q5, "formed once over the knot cell"** (sure). In `quotient_slopes`' doc this means once per call, not once per cell.
- **Q3, untested stand-down branches** (sure). No row reaches non-point span knots (the PR says so), the degree ceiling, a non-positive `b_k`, or a non-finite hull. All fall back to the old reading, so the risk is low.
- **Q3, an older ceiling is now loose** (unsure). `a_rational_walls_jet_is_tight_against_its_own_range` (`rect_enclosure.rs:731`) allows 4× on the same reading the new pin holds to 1.25×.
- **Q7, one axis's refusal drops both** (unsure). `Some((hull_of(pu?)?, hull_of(pv?)?))` discards a good `S_u` hull when `S_v`'s is not finite.
- **Q7, the sheared iso is outside the containment loop** (unsure). `injective.rs:39773-39790` still samples only the unsheared `wall`. The sheared reading is held by `is_zero` alone.
- **Fix mints a fresh instance?** Not of the dependency defect. It does mint the duplication above.

## Executed

Hosted only; no local cargo.

| run | what | result |
|---|---|---|
| 48627895916 | `geom`, `rect_enclosure` rows plus my two probes | 14 of 15; the red was my wide fixture: `NurbsSurface::new` refuses non-point weights (`CarrierWeightNotAPoint`) |
| 48628835499 | wide-control probe, lifted through `map_scalar` | green |
| 48630904981 | demos tour suite, `ci` profile | 98 of 98 |
| 48633524782 | slow set, `topo` and `sweep` (1,669 rows) | **still running** |

Locally: `scripts/work.py lint` and `scripts/slow_set.py --expr` in my clone, `gh` log and artifact reads.

## Not checked

- The slow-set result above, and `editor-core`'s 623 slow rows.
- `Embedded` on the frozen head: the instrument is not on this branch.
- The measurement tables beyond the two gate-log lines, and the "1.4× to 15×, median 4.7×" figure beyond the mutant's one failure.
- The 2×2 column and the local timings.
- The pre-existing builders in `derivative.rs` (`cell_whole`, `first_raised`, `Raised::of`) line by line.
- `git blame` for comment age.

## Left behind

- Remote branch `nurbs/review-8913-r1-probe` at `9b3d78abe1`: four MEASUREMENT ONLY commits, no trailer. It holds two probe tests appended to `rect_enclosure.rs`, a modified `probe.yml`, and `review-probe-filters.txt`. Not for merge; delete when done.
- Clone at `~/.local/share/cad-work/rv8913-r1/repo`; scratch files under `/tmp/claude-1000/s/855251115969/scratchpad`.
- A few of my foreground `gh run watch` polls were moved to the background by the harness. All have exited; none is armed.
- Nothing pushed to `nurbs/rect-jet-quotient`; nothing merged; no comment posted.

