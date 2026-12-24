# Review of PR 10641 at adf0c7abd057f1b8ac27c808b046a906a53f7817 (lane canal-rev-i)

**Verdict: APPROVE-WITH-FIXES.** I found no enclosure that misses the true value, by derivation or in any program. The fixes owed are:
- one cost defect: where the rule declines cells, a many-span face now costs quadratically in its spans (M1);
- two rows for the two uncaught faults, which I have written;
- some text that is no longer true.

**No hosted test has run on this head.** `gate ok` shows success, but every job under it was skipped because the PR is a draft.

"Demonstrated" means a release build of geom-brep's lib tests with my probes. They are in `/home/user/scratch-canal-rev-i/probes.patch`, which applies to the head. The logs are beside it. Timings are from a loaded, shared machine, so read them as ratios.

## Findings

**M1. MAJOR (cost, not soundness). A face whose cells the rule declines costs quadratically in its spans.** `rational.rs:304` (`on_grid`). DEMONSTRATED. Sure.
- Each declined cell calls `grid_patch` as a face of its own. That rebuilds the refined nets of the *whole* net (`RefinedNet::of(&net.homogeneous())`) for every cell.
- Measured on 2×2-degree spans in one row, weights 1 and 3000, round 0:

| spans | grid, whole face | grid, a cell at a time | the lane now |
|---|---|---|---|
| 32 | 1.35 s | 1.23 s | 2.6 s |
| 128 | 4.6 s | 6.5 s | 13.3 s |
| 512 | 16.7 s | 126.8 s | 158.8 s |

- `review_6092_delta_probes::a_many_span_faces_set_up_is_linear_in_its_span_cells` exists to forbid this shape. It runs with weights of 1 by default, so it never reaches this lane.
- Declining is not only for extreme weights. On one-span nets whose control points are intervals, the rule declined:
  - flux, at a half-width of 1e-9 m on unit-size patches of degree 3×3, and of 3×2 ten units from the origin;
  - flux and area, at 1e-6 for 3×2 and above.
- The cause: the controls' width enters the high Chebyshev coefficients and is multiplied by τ_k. A fitted fillet is 3×2 with hundreds of spans. I did not trace whether a real body reaches the lane with controls that wide (unsure).
- Setting the grid lane up once for all the declined cells would remove it.

**m1. MINOR. The work of a declined cell is not charged.** `rational.rs:312` (`work`). By inspection. Sure.
- A declined flux has spent up to 64 readings. At `W_READING` = 215 that is 13,760 units, but `work` charges the grid's cells alone (640 at round 0). `KERNEL_QUESTION_WORK` therefore understates such a face by up to about 20 times.
- `W_READING` is stated for 81 nodes, but degree 4 on both axes reads 169. DEMONSTRATED: 0.75 ms a flux reading there, against 0.30 to 0.41 ms at degrees 2 and 3.

**m2. MINOR. The flux can be wider than the grid's, by up to seven orders.** `ellipse.rs:79` (`FLUX_SHARE`). DEMONSTRATED. Sure.
- Net: the plate `(u, v, 1)` as degree 2×2 over the weight `w(u)w(v)`, linear in each, ratio 2.

| round | rule's flux width | grid's |
|---|---|---|
| 0 | 3.4e-7 | 4.2e-14 |
| 1 | 8.3e-9 | 1.2e-13 |
| 2 | 2.7e-10 | 4.6e-13 |

- It is still about 10 times wider at round 0 with the plate bent by 1e-5.
- Reason: `f` is constant, so the grid's second derivatives vanish. The rule bounds `N` and `w³` apart, so it cannot see `w³/w³` cancel.
- With interval controls 1e-4 in half-width it is also wider: 1.1 to 1.3 times at 1×1, 3.5 to 7.3 times at 2×1.
- I found no caller that is harmed. Both enclosures are sound, and a tighter target takes a round or two more.
- The PR body does say the flux half is no theorem. The row's own doc, "**and the rule no wider**", states it flatly for both.

**m3. MINOR. Two terms that no row catches: both are right, both are needed, and here is a row for each.** DEMONSTRATED. I planted each fault, and all six rows of `ellipse/rows.rs` stayed green.
- *The tail `2sr + r²`* (`ellipse.rs:829`). Without it the function's claim is false. Row: call `square_gap` with `M = 1 + T_6/2048` (8×1 terms) and `σ = 1`, and assert `gap ≥ 2/2048 + 2^-22`. It reads 9.768e-4 now, and 0 with the fault.
  - I found no *area* that the fault makes wrong, in 4,000 degree-4 nets built to provoke it: the remainder covers it. So test the function directly.
- *The cap* (`ellipse.rs:451`). Row: a shallow cylinder arc by a ruled line, asserting that `Reading::grid` is at most the grid's area width.
  - At 0.2 rad it holds 2.50e-4 against the grid's 3.16e-4. Uncapped it holds 6.25e-4.
  - At 0.01 rad it is 3.1e-8 against 4.0e-8. Uncapped, 1.6e-6.
  - More direct still: `grid_width` of a normal that turns and keeps its length must be 0. It is 2.5e-2 uncapped.

**m4. MINOR. Four pinned widths no longer guard anything.** `crates/geom-brep/tests/review_r1_rational_probes.rs:82, 90, 96, 99`. DEMONSTRATED. Sure.
- The Möbius cylinder, quarter torus, sphere octant and 1 km cylinder now meet the target even at 1e-12, the tightest ε the repo runs. `pin_floor` does nothing on a carrier that certifies, so those constants are never compared.
- `HYPAR_FLOOR` and `SQUARE_FLOOR` still bite (both end at `Wall`).
- Line 716 ("stops short at 1e-12") is now false.
- The PR does not report this. The file's own reason for the pins is that a refusal ten times worse would otherwise read green.

**m5. MINOR. Text that the change made false.** By inspection. Sure.
- `review_r1_rational_probes.rs:1157`: "meets its target at round 3". The assertion below it now says one round.
- `sign_walk_plus_v.rs:388-390` and `:403-404` still state "never fewer, because the continuation resumes every face" as a general truth. The roster's new doc, 340 lines above, says it is false where walls refine at different rates.
- `run.rs:417`: "`cost` states a round's work without running it". On this lane `cost` takes the round-0 readings if nothing has yet.
- `work/vigil/measurements-have-no-mechanical-guard.md:103` cites the envelope table in `props/quad/`, which this PR deletes.

**n1. NOTE. The typed refusal of a pad that is no number was lost.** DEMONSTRATED at `nurbs_patch_face_rounds`. With a NaN `boundary_defect` the grid answers `QuadratureUnsupported`. The rule's path answers `Ok` with refused intervals. I know of no caller that passes one.

**n2. NOTE.** `position_bound` (`rational.rs:410`) folds with `f64::max`, which drops a NaN. `geom_core::interval::max_bound` exists for that reason. The cell that holds such a point should refuse anyway (likely).

## The claims

1. **Remainder: holds.** I derived it before reading the author's.
   - Truncation is `2F ρ^-d/(ρ-1)`, `d = m+1` for even `m`, and the factor is `1 + λ`. The tensor split gives `R_u + λ_u R_v`, and no term is missing.
   - `N` and `M` have degree at most `3p-1`, and `m` is 8 or 12, so interpolation at the nodes is exact.
   - `w`'s zeros are excluded by `c_00 - Σ|c|τ > 0` on the same ellipse with the other variable real, separately for each axis. Where that fails, no ellipse qualifies.
   - Every sup is the upper end of interval arithmetic, and the integer matrices fit `i128` and `ratio`'s range.
2. **Area's root: holds.**
   - `σ > 0` is proved on the ellipse for the first term and on the whole piece for the defect. The defect is charged in full and only below.
   - Tried: a line, a point, a 1e-9 sliver, a cusp, a fold, a saddle fold, and poles. All held.
3. **Halving and fallback: holds for soundness.**
   - Each piece goes to exactly one sum per quantity. The loop ends by 64 readings plus what is already stacked. A sum that does not certify goes to the grid.
   - A clipped rectangle and repeated knots held against the oracle. Cost: M1.
4. **Tightness.**
   - Area: the argument is right, and I found no wider net. It leaves out the rounding width of the node sum, which never mattered in my runs.
   - Flux: false in general, see m2.
5. **Planted faults:** see m3.
6. **Changed rows.**
   - The claim "gate plus continuation runs no fewer rounds" is relied on by no code or doc that I found in `topo`. It lives only in the test's comments, so replacing the bodies is right.
   - What was lost is m4.
   - Also thinner: the edited sign-walk and continuation rows ask degree-5 walls, which are the grid's. A walk resuming cells of the *new* rule past round 0 is still held by topo's conic-torus whole-against-tiles rows. I did not find another (unsure).
   - The blade's new bits hold the independent volume in its doc.
7. **Oracles: nothing missed.** Mine is Cox–de Boor with Gauss–Legendre, written apart from the kernel.
   - 600 random nets at three rounds: degrees 1 to 4, one to three spans with repeated knots, folded, weights ranging over thousands, up to 1e6 from the origin, sizes down to 1e-6, and poles.
   - The same nets at rounds 0 and 1: neither flux nor area wider than the grid's.
   - Interval controls: ten random members of each of 70 nets, all held.
   - Real fillets at 1e-6 and 1e-8: the truth sits near the middle of flux ±5.4e-14 and ±4.8e-14 m³.
8. **Cost.**
   - The fillet row does count work, at most eight readings a span and no grid line. No row counts what a *declined* cell costs.
   - Faster: a rational band of 256 spans, 0.60 s against 13.5 s. Bicubic, 2.6 s against 24.5 s.
   - Slower: 41 to 87% of the random nets of every other kind, strongly curved, folded, many-span, far, thin or widely weighted. The median is up to about 1.9 times, the worst 4.8. Only the mild nets were mostly faster (median 0.25 to 0.35 of the grid's time). The PR gives no figure for a slower case.

## Deviations from the spec
- "Well under a second, no wider than before, a row counts the work": met for the tee's band, by the PR's own timings, which I did not repeat.
- Reported in the PR: moved rows, new budgets, the two uncaught faults, polynomial bands left on the grid (with a row in `work/quad/`).
- Not reported: M1, m1, m4, the flux counterexample, and the deletion of the measured envelope table from `rational.rs`'s docs.

## Style

Questions exercised: Q1 to Q8.

- **Idiom and structure: 3/5.** The rule is one type with a narrow surface. But `Rule::read` (`ellipse.rs:593`) runs about 190 lines under an `allow`, and fills `Reading` in two stages with placeholder zeros.
- **Test quality: 3/5.** Closed forms and the folded strip are good rows that can fail. Against that: the two uncaught faults, no row for a declined cell, and four dead pins.
- **Doc and comment honesty: 4/5.** The header's argument is complete and checks out line by line, and the PR body discloses its gaps. Marked down for m2's row doc and m5.

Those that matter most come first:
- `rational.rs:304`: a cell read "as a face of its own" hides that set-up is per net. This is M1's root. Look for the same shape wherever a lane is re-entered per cell. (sure)
- `ellipse.rs:839` (`cell`): two quantities share one loop through shadowed flags (`for_flux`, `for_area`), two `Option` sums, two counters and an axis chosen in two places. It took me longest to verify. Two passes over one memo of readings, or one small state per quantity, would read better. (likely)
- `ellipse.rs:208` (`chebyshev_rows`) and `net.rs`'s `newton_cotes_weights` each build the Lagrange polynomials by the same integer convolution. (sure)
- `ellipse.rs:123` (`choose`) is one more binomial. `geom-core/src/spline/pieces.rs`, `pcurve_cache/patch.rs`, `contact.rs`, `node_rows.rs` and `ssi/pair.rs` have others. The `i128` type is a reason, and it is not stated. (likely)
- `ellipse.rs:740`: the Chebyshev values at the nodes are the same for every piece, but are recomputed at every area reading. They belong in `Axis`, beside `basis`. (sure)
- `square_gap` takes `&self` and never uses it. (sure)
- `grid_width` "asks the piece to be the whole span", but `read` computes it for every area piece and `cell` uses only the first. An invariant kept by convention, and wasted work. (sure)
- `MAX_READS`'s doc says that past 64 "the grid rules cost less". By this PR's own weights the grid's round-0 flux is about three readings, so the constant is a budget and no break-even point. (likely)
- `rational.rs:273`, "a function of that cell alone": the area also depends on whether the first request read every cell. (unsure that it matters)
- `rows.rs`, doc of `every_round_holds_the_closed_forms`: one line runs far past the wrap. (sure)

## Not checked
- The author's ten caught faults, the before-and-after timings, and the whole-body table.
- The existing suites, and any run of the edited sweep and topo rows (read only).
- Bodies through `topo`, so M1 and m2 are shown at the lane's level.
- PR 10443's and PR 10442's own work.

## Gate runs looked up
- Hosted, on adf0c7abd05: `gate ok` success, `change filter` and `merge ref` success, and **every test, lint, slow and demo job skipped** (draft PR). That green is no evidence.
- The PR body reports local suites on this head, and says clippy refuses two `unwrap()` lines in `blend_fit/spine.rs`, fixed on `canal/band-fit` (1ace67b6aa8) but not merged here. Before the merge, that commit has to come in, and the gate has to run on the resulting head.

The target directory is deleted. The clone is kept, clean, at the frozen head.

