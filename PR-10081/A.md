# Review of PR 10081 (`boxes/one-chart-window`, frozen head `839f41285e`)

**Verdict: APPROVE-WITH-FIXES.** No cover missed a point of its face in anything I could build. The fixes are test rows and one tracker row: one soundness-critical branch has no row at all, in the fast or the slow set.

Review branch: `boxes/one-chart-window-review-XXXXXX`, commit `REVIEWCOMMIT` (probe rows only, no source change).

## Findings

**MAJOR:** none.

**1. MINOR, DEMONSTRATED, sure — no row guards `latitude_window`'s fold over several loops** (`crates/topo/src/cover.rs:2296`, and `poles_held`'s sum over several loops, `:2358`).
- Mutant: `for lp in loops.iter().take(1)` (only the first loop's latitudes read).
- Result: topo fast set 5751/5751 pass; sweep fast set 3024/3024 pass; my 142 named cuts pass.
- Cause: every sphere a revolve builds keeps its seam, so every several-loop face in `sweep` closes on its outer loop and never reaches this branch. The two slow sampling tests are the same.
- Probe `review_probe_a_seamless_zone_lies_in_its_cover` (topo, 0.06 s): green at head; under the mutant "zone [-0.5, 0.3]: a point stands 8.0e-1 off its cover" (cover spans [-0.5000000027, -0.4999999973]).
- So "on one loop or on several", and claim 2's "several winding loops", rested on no executed row until this probe.

**2. MINOR, DEMONSTRATED, sure — no row pins the radius the no-pole azimuth slack is read at** (`cover.rs:1627-1629`, `PeriodicChartWindow::sphere`).
- Mutant: the equator's `r` in place of `nearest`. Topo fast, sweep fast and my named cuts all pass.
- The author's "slack zero" break is red, but a slack too small by `cos v` is not; at a rim 1e-3 off the axis the two differ a thousandfold.
- The torus has such a row (`the_depth_gaps_cover_holds_a_torus_face_whose_rows_sit_half_an_eps_off`); the sphere has none, since no fixture places a stored row ε off its edge at high latitude. I did not write one.

**3. NOTE, DEMONSTRATED, sure — `on_sheet`'s refusal has no row** (`cover.rs:1762`). With the guard never refusing, topo fast and sweep fast pass. None of my bodies produced a hull past the sheet, so it reads as defensive; a row or a note at the site would say which.

**4. MINOR, BY-INSPECTION, sure — `a-spindle-faces-cover-is-its-whole-tube` is closed with a residual no open row carries.** Its closing text and the PR body both say a spindle reads no azimuth and an apple wedge still covers its carrier's region. The re-stated `sphere-operand-box-is-the-whole-ball` is about spheres only; no open `work/boxes` row mentions either.

**5. NOTE, BY-INSPECTION, likely — the embedding walk and the torus arm changed too.** `bounded_chart_window` is shared, so `clearance::window_of` now gets windows for ringed torus, cylinder and sphere faces and for winding sphere and spindle faces. The body names `window_of` only for the two-pole case. I found nothing wrong in it (caps and poles are read as before); it is wider than the title says.

**6. NOTE, BY-INSPECTION, sure — a face with a null strut at a pole now reads its whole ball.** The strut has no row, so every reading falls through. `pole_slit_window` dropped its strutted variant; the topo row that took over checks the decided lift, not the cover. Sound, looser, and covered by the rowless filing in spirit only.

**7. NOTE — cut faces are never read at `Interval`** (the author's cuts and mine are `f64`); revolved shapes are.

## The eleven claims

1. **Held.** Rederived the three arguments (bounded side, latitude zone, strip with caps) and found no gap. Executed, 0 misses:
   - 142 named cuts in three poses: pole at a vertex, edge through a pole, lune, half through the axis, pins round one and both poles, near-pole lids; on ball, zone, dome, lemon, apple and reflex wedge.
   - 135 bodies from random sector cuts (5 seeds, 3 ε), about 525 windowed face-poses: reflex outlines, rings, pole vertices.
   - 38 random brick cuts; 23 shapes turned inside out (`Body::revert`); 106 shape-scales at radii 1e-6 to 1e2; 334 seamless caps over a grid of height and tilt; 5 seamless zones.
   - Radii 1e4 and 1e6 do not build at the witness tolerance, so huge radii are not settled.
2. **Held, with finding 1.** The lift decides a pole joint on the face's side (`pcurves/decision.rs` `singular_turn`), so a pole on the boundary winds the right way. A wrong pole there would only loosen, since such a hull already reaches that pole. A face holding both poles cannot have a winding loop, so the area sign is enough. Twin-sheet loops are filtered out.
3. **Held.** Cap radius `ρ₀ + 2a`, rim latitude `atan2(√(r² − cap²), cap)`, slack `π·a/ρ₀` with the guard `a ≤ ρ₀/2`, and the no-pole radius `min(r·cos) − 2a` all check out. The mutant that drops the caps when both poles are reached is red in my sector probe (3 misses).
4. **Held.** A face lies left of every loop, so any closing loop of positive area along the sense bounds a disc that holds it, whichever loop comes first. The cap argument applies to the filled disc.
5. **Held by inspection.** `chart_box` is documented conservative on every arm, and the pieces' ends are the span's own. The swept caps hold; two of them trip the fixture's own tightness allowance (see Style).
6. **Held; the band premise is as filed.** Callers are unchanged from the swept list; `face_cover_within` is still the one door for a foreign band. Mirror drops rows, revert keeps them and reads right, rowless and strutted loops read no window.
7. **Not settled independently.** I did not re-measure the 329. Reading it: sound, named in the PR and filed, so it meets the spec's letter. The partial revolve's closing merge uses the cover as a lever, so a looser one could turn a decision into an escalation on a large thin wedge; the suite shows none. Acceptable as a filed follow-up, not a repair owed here.
8. **Not falsified; not re-run.** It follows from claim 1 for parted pairs. I ran no main-against-head differential.
9. **Held by inspection.** Every bracket branch errs loose: `structure_positive` for clear and bounded side, `is_none_or(≥ TURN)` for the whole turn. `on_sheet` proceeds when undecided, which matters only within an enclosure's width. Duals not executed.
10. **Broken in one place** (finding 4). The four rows on other slates are about deleted code, and `work.py lint` is clean.
11. **Broken: the fast rows are not enough, and neither is the slow set** (findings 1 to 3). A complement given a window is caught by two fast topo rows (`a_sheet_windows_side_reads_alike_reverted`, `a_seamless_cap_lies_in_the_zone_its_cover_reads`).

## Spec deviations

- **Reported:** cylinder and cone arms read no window; rowless faces lose theirs; the band premise; the tilted cut across the seam stays the ball; a spindle reads no azimuth.
- **Silent:** findings 5 and 6. "Rows sample faces of every shape above" is unmet for seamless several-loop faces (finding 1). The cylinder and cone departure has no follow-up filed.

## Rubric

- **Idiom and structure: 4.** One builder for three arms and integer turn sums; the side and pole reading is minted beside three existing ones.
- **Test quality: 3.** Broad sampling and nine mutants, but one branch unexecuted, one constant unpinned, and the broad rows in the slow set.
- **Doc and comment honesty: 4.** The proof is true as far as I could check; a few stale or under-explained sentences.

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

- **(matters most) Q1, likely.** `cover.rs:2359` `poles_held` with `signed_area` is a fourth reader of which pole or side a face holds, beside `geom-brep/src/props/curved.rs:4773` `sphere_loop_side` and `:5298` `pole_side`, `pcurves/decision.rs:1512` `face_above`, and `clearance.rs:6142` `winds_nowhere` with `cover.rs:1140` `cone_hull_may_miss_apex`. The unit removed one borrowed reading and minted its own.
- **(matters most) Q2/Q7, likely.** `cover.rs:1730-1737`: "a reader that takes `u` takes the caps too" is held by prose over `pub(crate)` fields. The two readers honour it differently: `window_cover` ignores `poles` when `cap` is `None`; `window_of` drops `u` when both poles are reached.
- **(matters most) Q3, sure.** Finding 1's class: a sampling row proves only the shapes its builder can make. Look for the same in the torus rows, whose every several-loop face also closes on its outer loop.
- Q1, sure. "Is this a whole turn" is spelled four ways: `cover.rs:516-520`, `:1576-1578`, `:1634-1636`, `clearance.rs:5750` and `:5975`.
- Q1, likely. A pole is "reached" by two rules, `cover.rs:1621` (within the cap's reach) and `:2318` (at the sheet's end), feeding one `poles` field.
- Q1, unsure. Two folds of a loop's latitudes: `cover.rs:1501-1524` (harmonic only) and `:2296-2314` (any image, by pieces).
- Q2, likely. The proof sits on `PeriodicChartWindow` (`:1316-1457`), but half the mechanism is outside it (`is_bounded_side`, `latitude_window`, `poles_held`, `window_cover`). Its header says "one fold of its loops' lift", which a latitude window is not, and `open_loop`'s second-loop guard (`:1490`) is no longer reachable from the production door.
- Q3, sure. `props_sphere_cap_door.rs:652-664`: the `0.25·|end − pole|` allowance is fitted to the 18 tested points. At z = ±0.95, tilt 2.86 a sound cover overshoots by 2.3e-4 against 1.75e-4 allowed.
- Q3, unsure. `a_sphere_or_spindle_cover_holds_its_face.rs` `samples` keeps only draws the containment door places on the face; if that door thinned them, `points.len() &gt; 25` would still pass on edge points alone.
- Q5, sure. `cover.rs:1817-1819`: `face_window_steps` still says its steps are what "the torus arm and the test rows read".
- Q5, unsure. `cover.rs:1404-1408` says the reader "ends `v` past each pole it reaches"; `window_cover` does not when `u` is the whole turn. Sound, but the doc does not say why that reader may skip it.
- Q5/Q6, sure. `cover.rs:2246` "the one door for every carrier with such a window" while the cover's cylinder arm does not enter it; disclosed, not scheduled.
- Q6, sure. The cost figures and the 97,000-read differential were taken on the tree before the merges with a harness that is not in the tree; nothing takes them again.
- Q4, sure. No source or design page still cites the deleted names as live. `work/` rows keep them as dated history, and the audit's F26 is restated.
- Q7, unsure. `window_cover` zips `poles` with `[south, north]` zones by array order (`:533-541`), a convention written in three places.
- Q8, unsure. `cover.rs` is 3,747 lines; the window, the side reading and the chart boundary would make a module.

## Probe rows worth keeping (all in `REVIEWCOMMIT`)

- `crates/topo/tests/props_sphere_cap_door.rs`: `review_seamless_zone` with `review_probe_a_seamless_zone_lies_in_its_cover`. This is the row finding 1 needs.
- Same file: `review_probe_seamless_caps_swept`, once the fixture's tightness allowance is a property.
- `crates/sweep/tests/a_sphere_or_spindle_cover_holds_its_face.rs`: `review_probe_named_cuts` (the pole-on-boundary tools), `review_probe_latlon_cuts`, `review_probe_reverted`. These are slow-set material and print rather than assert shape counts.

## What I ran and did not

- **Ran:** the probes above; mutants as env switches in my checkout (removed before the commit). The complement-given-a-window mutant ran on topo's fast set (2 red); the three survivors (findings 1 to 3) on topo's and sweep's whole fast sets, all green; the both-poles-caps mutant on my sector probe (red). Sector probe at ε 1e-6 and 1e-12; topo probes at both. `work.py lint`.
- **Did not run:** the unmutated suites as such, viewer, demos, mesh, editor-core, the slow set as a whole, clippy, fmt, the gates, any dual scalar, any main-against-head differential.
- One sweep mutant run was killed by my own time limit and restarted; its 4 "failures" were the kill signal.
- **Glimpse:** nothing of the other review. A repository-wide grep printed two lines of `analysis/oneround/turn-lever/acceptance-merged.md` (unrelated) and old rows of `docs/DUAL-REVIEW-LOG.md` for PRs 4046 and 4573; I read no further.
- (times removed)
