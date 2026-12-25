# Review of PR 11070, head 9d4b7c6538c (merge base 5dbf8a8a4bb)

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR. Any touch at a corner that has a spline edge beside a spline face passes on main and is undecided here. Plain `union` of a loft reaches it, and neither the PR body nor a tracker row says so.

The rest holds up well. I found no body that crosses itself and passes, and no decided verdict that was wrong because of an edge's direction error. On the keel family, main was wrong on 19 of 60 bodies and the head on none.

## MAJOR

**M1. A corner of a spline face, touched, goes from pass to undecided. DEMONSTRATED.**
- **Where:** `census.rs:13319` (`departure`) returns the `Err` of `ground::spline_direction`. `along_faces` (`ground.rs:152`) gives `None` whenever a face is a spline, because its normal reads as poison.
- **Main:** it read a spline face at a corner. `Link::tangent_of`'s doc still refuses a spline face only "held anywhere but a corner".
- **Repro by kernel operations only** (`probe_x_loft_corner.rs`):
  - `loft_body` of three squares, half-sides `[1, 1.4, 1]`, degree 2, z = 0, 1, 2.
  - `union` with a post sunk in its top.
  - `union` with a brick `[1,2]×[1,2]×[2,3]` already joined to an arm.
  - The result is one solid that touches itself at `(1,1,2)`. It was read with the op's own records.

| Loft (half-sides, turn per station, degree) | main, ε 1e-9 | head, ε 1e-9 and 1e-6 |
|---|---|---|
| `[1, 1.4, 1]`, 0, 2 | `Ok(())` | `BoundaryCrossesItselfUndecided`, `Curved(Unreadable)` |
| `[1.4, 1, 1]`, 0, 2 | `Ok(())` | the same |
| `[1, 1.2, 1]`, 0.2, 2 | `Ok(())` | the same |
| `[1, 1.2, 1]`, 0, 1 | `Ok(())` | the same |

- **Second body** (`bodies_probe_x::probe_spline_face_corner`): two voids in a block that meet at a corner, one under a spline top with two spline rims. Main passes it at 1e-9 and 1e-6. The head leaves it undecided at 1e-9, 1e-6 and 1.37e-12. With line rims it passes on both.
- **Disclosure:**
  - The PR body says only that the *wedge* beside a spline face stays as on main.
  - The README has half a sentence ("or are splines, which have no curvature bound here"), with no *Not yet* and no row.
  - The filed P1 covers the wedge alone.
- The wedge path was given a fallback for exactly this case (`curved_edge_at`), and the vertex path was not.
- Main's pass does rest on a fitted slope, so undecided may be the right interim answer. It has to be chosen, stated, pinned by a row and filed. Otherwise the direction should be read as `n₁ × n₂` with the spline's own normal.

## MINOR

**m1. The row for the error bound does not go red for the bug it names. DEMONSTRATED.**
- `ground_rows.rs:109` says "Red with a bound … one factor of `sin θ` short".
- I dropped `/ sin` from `turn` at `ground.rs:220`, and the row stayed green.
- Its smallest θ is 0.05, where the bound's constants cover the missing factor.

**m2. Six more soundness charges have no row. DEMONSTRATED** by mutants. All 14 new fast `f64` rows stay green with each of these removed:
- `turned_band`'s whole charge (`census.rs:3555`).
- `along_tangency`'s premise that the gap beats `here + strays + tilt + third` (`ground.rs:287`). My fuzz picks wrong arms without it, off by 0.5 to 1.2 rad.
- The drift of a chord (`picture.rs`, `of_chord`).
- The handling of rays with an error in `meet` and `meet_to_clear`.
- `as_astray_as` on a cut.
- The `shorter²` scaling of `slip` in `stray_over`.

In 4½ minutes of link fuzz each, the chord, `meet` and cut mutants produced no flip beyond those in m3, so those three may be only conservative.

**m3. The error of a face's own plane is not charged against another sheet's ray. DEMONSTRATED at link level; no body built.**
- The two faces' normals at `p` are off those at the edge by the same `lean = κρ`. A ray known exactly is read against such a plane with no charge.
- Random corner pairs, ε 1e-9: 38 of 4,028 links whose exact reading is a rest read as `Crossing`. None went from crossing to rest.
- With the planes exact and only the directions in error there were no flips.
- So the README's "a verdict given is one that the true direction gives too" (line 169) holds for the direction and not for the plane.
- `turned_band`'s doc admits the same gap for wedges ("the band has always stood for the rest"), although `lean` is already computed and dropped in `curved_edge_at`. I did not measure a wrong wedge verdict.
- Main has the same gap.

**m4. Edges between two faces that do not cross to second order lose their reading, also undisclosed.**
- A spline seam with one surface on both sides gives `None` (DEMONSTRATED at `along_faces`).
- By inspection, a self-touch at such a vertex or inside such an edge is refused, and so is a wedge along one (`census.rs:8698`). Main read all of these. I built no body.

**m5. An unfiled reader of a spline's end slope. BY-INSPECTION.** `census/curved.rs:692` (`runs_cover`, closure `leaves`) takes the sign of `own.deriv(t) · run.deriv(at)` at a run's end. A certified spline may leave its end backward, as the PR's own `hook` row shows, and then a run is said to carry a place when it does not. The Siblings list misses it.

## NOTE

- **n1.** `README.md:127` and `ground.rs:297` say the stretch taken is the shortest that satisfies the premise. The loop stops at the first failure after a success, so it is the shortest of the first unbroken run from the far end. I found no wrong arm from it.
- **n2.** Where `sin θ · extent` falls between the band's two ends, the edge has no direction. In my fuzz at 1e-9 most reads below θ ≈ 1e-3 were unread. Main decided those.

## The claims

1. **Error bound: held.** Traced sections of plane, cylinder, cone, sphere and torus pairs; θ from 1e-7 to 1.57; radii from 1 mm to 30 m; coordinates to 400 m; points up to ε off.
   - At 1e-9: 23,315 read, 0 outside the bound, worst ratio 0.083, 0 wrong way.
   - At 1e-6: 3,327 read, 0 outside, worst 0.066.
   - The crossing run at 1.37e-12 did not finish. `f64` only.
2. **Choice of arm: held, partly by argument.** The cubic term can turn a tangent-arm direction by tens of times its charged error, when `p` lies along the edge from the node. By my estimate the depth that this can hide is about 3ε at worst, under the escalation. No wrong verdict seen.
3. **The spline picks only the way: held.** 10,241 tangent reads at 1e-9 and 470 at 1.37e-12, every edge with a kinked start: 0 wrong arms.
4. **Drift: held for directions.** About 60,000 links with exact planes, 0 flips. Removing the drift gives flips both ways, so the fuzz can see the bug. See m3 for planes.
5. **Zero by the key: held.** The same fuzz names every edge, and no crossing became a rest. I found no counterexample by reading.
6. **Lens charges: held by reading.** The sign of `b₁` is sound even where `1 + cos φ` is small. The rows go red without the `K` charge and without the pinch skip.
7. **`turned_band`: held by reading** for the direction. The normal's first-order error is left out (m3), and no row covers the charge (m2).
8. **Spline bends: held** inside `second_order`, by a sweep over `.bend`, `deriv` and `Departure::of`. m5 is one tangent reader outside it.
9. **Bodies: held** for the keels. 60 random pockets (floor slope 0.16 to 1.16 rad, random angle and end slope):
   - Head at 1e-9 and 1e-6: 29 of 29 sagging cross, 31 of 31 arching pass.
   - Main at 1e-9: 6 of 29 sagging pass and 13 of 31 arching are called crossings.
   - At 1.37e-12 only 13 of the 60 built. The ten that got a tier 3′ verdict were right.
   - `cone ∖ rod` was not confirmed here (see "Not checked").
10. **No sound body refused: BROKEN** (M1, and m4 by reading).
11. **The filed P1: true for the wedge**, but it understates the reach, since the vertex reading beside a spline face changed too. I found no kernel operation that gives a wrong wedge verdict.
12. **New tests: partly.** Of 16 mutants, 9 turn a row red and 7 do not (m1, m2). The table's three keel-type verdict changes are real against main.
13. **Cost: not measured.** By reading, an edge that is not a spline costs one carrier match more. The box was too loaded for timings.

## Deviations

- Disclosed: the cubic term, the spline-face wedge, the apex lobe, the slow rows not back.
- Silent: M1 and m4. The row's *Done when* asks nothing about spline faces.
- No ratified clause looks changed beyond what the PR describes.

## Ratings

- **Idiom and structure: 3.** One ray that every reading reads is the right shape. `Dir` now carries an edge, a stray and a tangency flag, and the error combination is written out many times.
- **Tests: 3.** Closed-form directions, bodies built both ways and an `Interval` twin are strong. Seven of 16 mutants survive.
- **Honesty of docs and comments: 3.** Mostly careful, and it states its limits. It misses its one real regression, and one "Red with…" claim is untrue.

## Style

Questions exercised: Q1 to Q8.

- **(matters most) Q1, sure.** "Both errors, or the one there is" is written by hand at least six times with different combiners: `census.rs:3659` (max), `dir.rs:401`, `dir.rs:562`, `dir.rs:694`, `picture.rs:533` (max), `second_order.rs:1313` (`a + b + ab`). `Option<T>` for an error has no home for its own arithmetic. Look too at the `unwrap_or(T::zero())` calls beside them.
- **(matters most) Q7, sure.** `TangentFan::Edge.way: Option<bool>` (`link.rs:1347`) is `None` only "where a row names none", so a production type carries a test's case. It is also a bare bool beside a new `Way` enum.
- **(matters most) Q2, sure.** `turned_band` has about 45 lines of doc for eight of code. The last paragraph argues why a first-order error is not charged while the function takes the second-order one.
- **Q2, likely.** `no_bend` (`census.rs:13363`) returns poison and says "None reads it". `known` holds that by convention at each call. `Option` on `Bound::bend` would say it in the type.
- **Q5, likely.** `Stray::within` repeats `Error::Within` as a flag, and `weighted` and `plus` silently clear it. `runs_in_a_tangency`, which skips a decision, rests on that flag.
- **Q2, likely.** `strays` is `zero_width · 3` (`ground.rs:267`) with no reason for the 3. The README says only "what the spline may stand off its two faces".
- **Q7, likely.** `along_tangency` is some 90 lines with four shadowings of `on` and `to`, and a loop that means "last success before the first failure". It reads harder than its argument.
- **Q4, sure.** `Link::tangent_of`'s doc lists what is refused and was not updated for a spline edge at a corner.
- **Q7, unsure.** `link::Error` is a very general name for "how far a direction may stand off". It reads oddly in `Result`-heavy code.
- **Q3, unsure.** The cut torus row drops every `CensusUndecidable` before it asserts. It would still pass if more of the census became undecidable.

## What I ran

- Local builds of `topo --lib` on head and merge base, and of `sweep --test all` on head, at opt 0.
- One hosted probe on the merge base (run 51813513505). It gives main's loft results. I cancelled the head's hosted probe, still queued, after the local run answered.
- Existing `tangent_rows`, `lens_rows`, `ground::rows` and `fitted_slope_rows` at 1e-9: 75 of 75 pass.
- Probes are on `censusread/edge-direction-review-X-probe`; `PROBE_MUT=n` selects a mutant. **I also pushed a second branch, `censusread/edge-direction-review-X-probe-main`**, with the same bodies on the merge base.
- My target directory and the extra worktree are deleted.

## Not checked

- `cone ∖ rod` and the cut torus: started, not finished in 350 s on the loaded box.
- The rod file's slow rows and probe run 51806902108.
- My probes at `Interval`.
- Timings against main.
- A body for m3, m4 or m5.
- Overlap with #10855.

**Glimpse of the other lane:** while checking who held the build slot I saw the other reviewer's command line. It named a `sweep` test, `review_x_loft_touch`. My loft probe was already written, and had its result on main, before that. I opened nothing of theirs.
