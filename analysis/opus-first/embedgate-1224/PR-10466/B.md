# Review report, PR 10466

**Verdict: APPROVE-WITH-FIXES.** I found no false certificate. The fixes are test gaps: the bound's central ingredient is guarded by no row, and the exemption is guarded by the body only at ε 1e-12.

Head `7901fd53cc`, base `origin/main` `2b46aa1774`. All runs used one scratch build with mutants switched by environment variable.

## What was run

- **The PR's eight `wall_row` rows**: 8 of 8 at ε 1e-9, 1e-6 and 1e-12.
- **The body row** (`a_plane_cutting_a_swaying_wall_holds_with_it`): holds at all three ε.
- **The body's table**: reproduced. Each break turns the rows it names red (rate not read, image ignored, larger-for-sum, plane ignored, past/run conditions dropped, another edge, start only, two ends only, image error at points, rate across not read, exemption dropped, exemption for every carrier). With the carrier arm not asking, the body refuses `Departure` (580 splits, 1e-9).
- **My oracle** (`r10466-oracle.rs`): `departs` against sampled truth on random walls: bicubic, one cubic knot, and creased walls of degree 1 and 2. It varies the plane's lift and tilt, the image's error up to 3 ε, walls that cross or graze, cells of 1e-4 to 1, sizes 1e-3 to 1e3, and offsets to 1e5 sizes.
  - 6,000 cases at 1e-9, 6,000 at 1e-6, 4,000 at 1e-12: about 3,200 read, **0 past ε on the image, 0 on the wrong side**. Worst sum read was 0.999 ε.
  - It goes red when the image error is ignored (472 of 1,500), under larger-for-sum (142), with half the curve read (10) and with the rate across unread (9).
  - It does not catch the rate-term breaks. The PR's own row covers one; my tent row below covers another.
- **Neighbours**: `quadric::rows` 22 of 22, `a_row_read_alone…` 2 of 2, tracker lint clean.

## Findings

**MINOR 1. No row goes red if the wall's partials are enclosed at a stretch's middle only.** `crates/topo/src/injective/wall_row.rs:101-103`. Sure, demonstrated.
- With `all` read over the middle's window in place of the whole stretch, all eight rows stay green. So does my random oracle.
- My tent row then reads a wall **29 ε off the plane** (sum 58 ε) as held. The tent is a degree-1 wall with knots at 0.502, 0.512 and 0.522, between two middles.
- The real code refuses that tent at every height tried, 0.2 to 30 ε, so the code is sound at a knot. The guard is what's missing.
- The same holds for the chart curve's rate read at the middle only (`:103`): all rows stay green. I did not build a case that shows it unsound.

**MINOR 2. The body row guards the exemption only at ε 1e-12.** `crates/topo/src/injective.rs:24882`; `crates/sweep/tests/a_plane_across_a_spline_wall_is_read_along_their_edge.rs`. Sure, demonstrated.
- With `may_read` always false, the body still holds at 1e-9 and 1e-6.
- At 1e-12 it refuses `Departure` after 24 splits.
- So at the default ε only the unit row `a_wall_a_plane_may_sign_is_not_stuck_beside_a_stuck_part` holds the exemption, and it calls `unsigned_by_row` directly.

**MINOR 3. "Red for each condition dropped" is not true of two conditions.** `crates/topo/src/injective/wall_row/rows.rs:272-300`, guarding `wall_row.rs:52`. Sure, by inspection.
- No row sets `c.along.vertex`, so that clause can go unnoticed.
- No row asks `may_read` of a face that is no spline wall or of a map that is not `Chart` (`wall_row.rs:68`). "No other kind of pair is let through" is tested for the carrier only.

**NOTE 4. The mean value form across a closed edge's join omits the step there.** `wall_row.rs:96-107`. Unsure, by inspection.
- On a closed spline edge the curve's parameters can run through the join.
- The stretch holding the join takes the hull of both sides' derivatives, but the image's and the stored curve's steps at the join are in neither.
- The understatement is at most those steps, which the edge's end tolerance bounds. `ChartCurve::unmoved` on main has the same form. I built no case.

**NOTE 5. Claim 6 holds.** `injective.rs:23915-23916`. Likely, by inspection.
- `wall_row` is asked only where `sign_on` answers nothing, and a `Row` always answered nothing, so an earlier certificate is unchanged.
- A cell that used to fall through to the plane and graph arms can now return from the carrier arm. That includes `TurnContradicted` if the side read disagrees with tier 3; I saw no such case.

**NOTE 6. Cost.** `wall_row.rs:60`. Sure, by inspection.
- `leaves_by` runs before the free checks (is it a plane, a `Row`, a spline wall), which sit in `held`.
- So every unsigned curved piece under a cylinder, cone or sphere carrier pays one rate reading for nothing.
- I did not measure the body's 11 % figure.

**NOTE 7. Body-level reach.**
- Size 1e-3 holds, all four asks, in 55 to 85 splits.
- Size 1e3 and an offset of 1e3 are outside the fixture's session box.
- Size 1e-3 at offset 1 fails in the union itself (`SplineCrossingUnsettled`), upstream of this PR.

**NOTE 8. README wording.** `crates/topo/README.md` ("the error of the shared vertex or edge itself is held within ε separately") reads looser than the one summed ε this PR holds. The PR is the stricter. Unsure whether the page wants a sentence.

Claims 2 and 3 stood by reading and by the oracle:
- Taking the largest of each distance and summing covers every point.
- Row and carrier share the edge's parameter (`HeldRow::new(row, span)`). A stored curve run the other way is refused, not misread.
- The region argument is `present_curved`'s: columns each hold one curve point, and `c.t` is narrowed to the columns.
- A chart curve leaving the patch reads nothing.

## Style

- **Q1, matters most.** `may_read` (`wall_row.rs:66-70`) and `held` (`:77-83`) spell the admission twice (plane, `Chart`, spline wall, `Row`), and `departs` calls neither first. That a piece the exemption lets through is one `departs` can read deeper is held by hand. It works today only because a row with `past` or a vertex always has `run`. Likely.
- **Q1.** The identity `JetFrame` is written a second time (`wall_row.rs:86-90`, `quadric.rs:147-151`). Sure.
- **Q7.** `held` calls `geom_brep::spline_jet` directly where `Presented::image` and `jet_on` already read the same wall. Unsure whether those could serve.
- **Q7.** `bent`, `patch` and `net` in `quadric/rows.rs:21,60,104` were widened to `pub(in crate::injective)` and nothing outside uses them. Sure.
- **Q4.** `Zero::along`'s doc (`injective.rs:~4398`) says the carrier arm's signing "is `sign_on` with no partner". It is now also `wall_row::departs`. The conclusion still holds; the sentence is stale. Sure.
- **Q2.** `unsigned_by_row`'s doc (`injective.rs:24857-24866`) now carries a second "read off the code, not shown" premise: that a smaller cell may read the exempt side. Likely.
- **Q3.** The rows use `Psi::Linear`; production passes `Psi::Carrier(Implicit::Plane)`. Every plane normal in them is unit, so dropping the division by `|n|` (`wall_row.rs:104`) stays green. Low weight, since production normals are unit. Sure, run.
- **Q6.** "What it does not read" (other carriers, other faces, a side run on along the next edge) names no `work/` file. Only the reflex corner is filed. Unsure whether an existing embedsmooth file covers them.
- **Q5.** The module doc matches the code. `.config/nextest.toml:294-296` lists 42.4 s; I saw 47 to 67 s with other builds running, and 244 s at 1e-12.

## Ratings

- **Idiom and structure: 4.** Small, linear, refusal-typed; the admission is spelled twice.
- **Test quality: 3.** The table is honest and reproduces; the enclosure over the whole stretch, the bound's core, has no row.
- **Honesty of docs and comments: 4.** The body's claims held wherever I ran them; one row doc overclaims.

## Style questions exercised

Q1 through Q7. Q8 only as far as `first_order`, `sign_on`, `present_curved`, `graph_read` and `ChartCurve`.

## Not checked

- An end-to-end crossing body. My oracle hand-builds presentations, so `present_curved` is trusted, not tested.
- Walls with the columns along `V`, rational weights, and `Projected` or `Fitted` rows. The oracle uses `General` rows only.
- The closed-join case of finding 4.
- Topo's whole fast set, the two sweep tests without a verdict, clippy and `run-gates.sh`.
- The cost figures.

One of my oracle batches was stopped by a time limit and rerun smaller. Scratch files are in `/scratch/` as `r10466-*` (notes, oracle, mutant patch, logs). The tracked files are restored and the target directory is deleted.
