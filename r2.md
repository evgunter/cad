# Review of PR #8913 at `029a4549983b` (`nurbs/rect-jet-quotient`)

## Verdict: APPROVE-WITH-FIXES

No MAJOR. I could not make the new reading escape, by inspection or by hosted search, and the shipped rows go red on an unsound mutant. The two fixes are small: one is a tracker edit, the other a judgement call on a silent path.

## What I executed

All hosted, on `probe.yml`, from branch `nurbs/review-8913-r2-probe`; no local cargo.

| Run | Commit | What | Result |
|---|---|---|---|
| 48628744197 | `08ecce01b2` | default set of `surfaces_rect_enclosure`, plus my new row: 1,500 nets with wide control points (radius 1e-9 to 0.3), 3 corner members each, 6 rectangles, 31 samples | 11/11 green |
| 48629703429 | `08ecce01b2` | same with `slow=true`; shipped fuzz row raised ×500 (60,000 rectangles), exact-rational oracle raised ×300 (9,000 rectangles) | 14/14 green, 945 s |
| 48633251369 | `b52bd94a41` | unsound mutant (the ratio hull drops its first ratio), shipped effort | 3 red: the fuzz row, the exact oracle, and the pin's containment half |

I also read the PR's cited runs and the `gate-log` artifacts of the two spring runs.

## Claims

1. **The ratio hull contains S_d over the meet: holds** (`sure`, by inspection, with the hosted search finding no escape).
   - The convex-combination argument needs only every `b_k > 0`, which `hull_of` checks with `certainly_positive` on each piece before any ratio is used (`nurbs.rs:1921`).
   - `N_d` is raised to `W²`'s bidegree by `Raised::of`; the derivative is taken over the whole cell before the cut, so no chain-rule scale is owed.
   - `split_restrict` rounds outward at a ratio clamped to `[0, 1]` and refuses a cut out of order or NaN.
   - The cut takes `a.lo()` and `b.hi()` of point brackets already clipped into the span; a NaN end falls to the whole span, which is a superset.
   - Stand-downs are all conservative: either axis failing drops both, and a refused coefficient makes the hull uncertified.
   - Normalising weights by an interval maximum is sound, since any one real in it scales every weight.
2. **The meet is sound in every case: holds** (`sure`). `clip_to` returns `a` unchanged on NaI, empty or a miss, and keeps `a`'s decoration; `b` is certified and finite before it is read. It is not a dodge of what `certification-doors` guards (keeping `Real` out of certification files), but see MINOR-2.
3. **Other readers and the topo re-fixture: holds** (`likely`).
   - Every `rect_jet` reader is in `topo::injective` and consumes it as an enclosure.
   - Kernel and closure jobs are green on this head.
   - Probe 48618973361 is 595/596, on `c33c14c183`; head differs only by a `work/` commit.
   - The re-fixture is honest: on the sheared wall the centred form is loose because it hulls `y` and `z` apart, which no tightening of `rect_jet` removes. The containment loop still covers the unsheared wall.
4. **Census re-pin: holds** (`sure`). I counted 12 new reads: 10 in `quotient_slopes` (which names `is_certified()`) and 2 in `meet_vec`, giving 22/10. Each disposition matches the code.
5. **Pin, mutant, measurements, sweep:**
   - The pin and its mutant hold. The width ceiling goes red on degradation; run 48609474472 shows the cited message.
   - The spring measurement is confirmed from the artifacts: `Refused Budget Pairs` on 5v1/5v1 at 53.132 s before, `Embedded` at 72.758 s after.
   - The sweep is incomplete (MINOR-1).

**Gate:** the only red is `certified_endpoint_census`, and the only differing row is `injective.rs` at 348 against 346. This PR adds no `.lo()` or `.hi()` there. The reads came from PR 8904; the PR body's "PR 8910's to fix" names the fixer, not the source.

## Findings

- **MINOR-1 (by inspection, grep-confirmed): the class sweep missed an instance.**
  - `crates/geom-brep/src/pcurve_cache/rate.rs:464` (`net_rate`, described at `:34`) encloses a rational pcurve's `C′ = (A′ − C·w′)/w` over separately hulled `A′`, `w′`, `w` and `C` per Bézier stretch.
  - That is the swept class in a spelling the PR's grep could not match.
  - Scenario: the P3 row is fixed for `span_deriv` and `S_uv`, and the pcurve rate box stays several times wide on a rational arc with nothing on file.
  - Fix: name it in the sweep table and the P3 row, or say why it is out.
  - The table's line for `trimmed.rs` ("point quadrature, not an enclosure over a cell") also understates that file. `trimmed.rs:976-981` and `:500-510` describe a cell-range tangent hull the quotient rule widens, already filed as `quad/a-rational-charts-tangent-hull-refuses-monotone-pieces`.
- **MINOR-2 (by inspection): a disjoint pair is swallowed silently.**
  - `nurbs.rs:1943-1946`. The first push used `Certification::meet`, which answers NaI on an empty meet because that proves one argument wrong. The `clip_to` replacement returns the old reading.
  - Scenario: a future defect makes either reading unsound enough to miss the other; `rect_jet` then answers the old enclosure with no signal.
  - Unreachable while both are sound, so not blocking, but it trades fail-loud for a lint pass.
- **NOTE-1 (by inspection): the spring was not measured on this head.** Runs 48609393230 and 48609443697 ran branches whose `meet_vec` was `Certification::meet`. The bounds agree wherever both readings are sound, so I expect the result to transfer. Demos are skipped in this PR's CI.
- **NOTE-2: the "+37% per read" figure is a local measurement and I did not reproduce it.** It is plausible: the old reading is still computed in full and the new one forms `(2p, 2q)` grids on top.
- **NOTE-3 (by inspection): the non-point-knot stand-down is unreachable through `NurbsSurface::new`.** `net::carrier_knots` refuses wide knots (`nurbs.rs:1905-1909`). It costs 6 census reads and has no row, as the PR says.
- **NOTE-4: 8 of the 10 "asking" reads ask only by function scope.** The `is_certified()` in `quotient_slopes` guards the hull, not the knot or meet-end reads. The note's per-read arguments are correct; this is the census's stated blind spot 2.

## Style

Questions exercised: Q1 (prose and data sweeps), Q2, Q3, Q4, Q5, Q6, Q7. Q8 only in part: I read `nurbs.rs` 1513-1950 and outlined the rest.

- **Q1, `sure`: a fourth hand-written block builder.** `nurbs.rs:1883-1903` gathers the window's points and weights and builds `CellBlock::Points`, as do `ssi/enclose.rs:1690-1731`, `patch_bound.rs:1038-1049` and `props/quad/cells.rs:122-137`. Each picks its own origin. The shared piece has no home in `geom_core`.
- **Q1, `sure`: the cut closure repeats `ssi/enclose.rs:1879 inside`.** `nurbs.rs:1905-1914` is the same `AxisCut` rule. It is also the third reading of this span's knot ends in one file, after the two `clip_to_span` closures.
- **Q1, `likely`: `hull_of` re-spells an existing reading.** `QuotientPiece::coordinate_range` already gives the per-coordinate ratio range, and `patch_bound.rs:1113` uses it; `ssi/enclose.rs` has its own in `ratios` and `derivative_box`. The positivity-and-certified guard exists only in the new copy.
- **Q6, `sure`: the one-piece choice is unexplained at the site.** `RECT_JET_PIECE_SPLITS = 1` (`nurbs.rs:1856`) rests on a measurement that lives only in the PR body. Its siblings `STRETCH_PIECE_SPLITS` and `BLOCK_PIECE_SPLITS` carry theirs.
- **Q7, `likely`: a knob with one value.** The "halves a meet into pieces" machinery is threaded through for a constant of 1.
- **Q5, `likely`: "the width converges on `S_d`'s range as the meet shrinks" holds only in exact arithmetic.** `nurbs.rs:1867`. `blossom.rs:335-340` records the cut as up to 417× wider per coefficient unless met; on tiny meets the old reading carries the width.
- **Q4, `unsure`: `split_restrict`'s doc cites a premise this reader does not match.** It says `derivative`'s cut pieces "meet every cut box with the whole cell's". `rect_jet` meets with the quotient-of-hulls reading instead. The sentence may want widening.
- **Q3, `sure`: the pin can fail, with a small gap.** Its width half goes red on degradation. Its containment half uses `meets`, not containment; the exact oracle covers that.
- **Q2, `unsure`: the census note runs longer every re-pin.** `certified_endpoint_census.rs:772` now carries per-read arguments in a string nothing checks against the code.
- **Q7, `unsure`: silent `?` stand-downs on impossible index misses.** `control.get(k)?` and `weights.get(k)?` cannot be told apart from the legitimate stand-downs.

## Not checked

- The spring on this exact head.
- The 37% figure.
- Readers' verdicts beyond the cited probe and the green kernel and closure jobs.
- Wide weights or knots, which the constructor refuses.
- `nurbs.rs` outside lines 1513-1950.
- `Raised::of`, `product` and elevation, beyond their use; they are shared with SSI.

## Left behind

- Remote branch `nurbs/review-8913-r2-probe`, two commits. Its head `b52bd94a41` is unsound on purpose; never merge it, and it can be deleted. The commits carry the default identity and no trailer.
- Workspace clone at `/home/evan/.local/share/cad-work/rv8913-r2/repo`.
- Logs and two downloaded `gate-log` artifacts under `/tmp/claude-1000/s/855251115969/scratchpad/`.
- Nothing pushed to `nurbs/rect-jet-quotient`, nothing merged, no waiters armed, no processes killed.

