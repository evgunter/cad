# Review of PR 10412 at d76ccc8387 (base 06754acc3b)

**Verdict: APPROVE-WITH-FIXES.** The fix is right and I found no short answer from it, arcs included. No MAJOR in the diff. Two things to do: pin the half of the fix that only the random search holds (MINOR 1), and file a sibling fault in `topo` that the sweep missed (MINOR 2).

Harness: `review/leaning-pair` at ec17bcef4e, never to be merged. `probe/reviews/10412/mutants.patch` there switches the mutants by the env var `MUT`.

## Findings

**MINOR 1. Only the random search holds the extremes half of the fix.** DEMONSTRATED, sure.
- With `along` in the roots and not in the extremes, `a_small_leaning_circles_two_crossings_are_said_in_either_order` stays green.
- Only `no_order_answers_with_fewer_meetings_than_a_leaning_pair_has` goes red, on 24 of 30 seeds at its default depth. So about one run in five would pass that regression.
- A pose that catches it, small one first, 0 of 2: large circle r = 0.15916268378149825; small r = 1.6625899821493016e-7 at x = 0.1591626640262375; lean -4.9470126615869785e-3 toward 0.917093737144046. Replay: `CAD_FUZZ_SEED=0xa2a89802d0f8144f`, effort 1.
- `implementer-discipline.md` §8 asks for a found counterexample to be pinned.

**MINOR 2. A sibling on main: `topo::rim_wedge::crossings`, `Curve3::Circle` against `Locus::Rim`, loses both crossings in one order.** DEMONSTRATED at the function, sure. Reach to a body NOT shown.
- It asks whether the EDGE circle's swing over the RIM's plane may be zero (`maybe_zero(rr)`). For a large edge against a small leaning rim that swing is definite, so it takes the across-planes arm. The candidates land on the line where the planes meet, about the small rim's centre. `on_locus` drops them.
- Edge an arc of a 1 m circle, rim 5 µm on it: `Ok(Some([]))` at every lean I tried from 1e-8 to 1.8e-4, either sign. At 0 and 1e-9 it gives 2. With the roles swapped (small edge, large rim) it gives 2 at every lean.
- Row: `review_a_leaning_small_circle_keeps_both_crossings_in_either_role` in `rim_wedge.rs`. It prints and does not assert.
- It does not drop a part along an axis, so the body's sentence is true as worded. It is the same misreading, "one plane" judged at the wrong circle's size. `reach_as` reads it for its cuts, which `touch` and `departures` use. I found no tracker row for the lean. It predates this PR, so it needs a row and not a fix here.

**NOTE 3. Nothing says why the `Concentric` branch is safe.** BY-INSPECTION, sure. The tracker row's "Owed" asks for that reading, and neither the body nor the closing note answers. My argument is under claim 3.

**NOTE 4. The divisor is nearly free.** DEMONSTRATED, sure. `x + r₂` or `2r₂` in place of `√(x² + along²) + r₂` passes the `curve_pair` rows I ran (404, fuzz-named ones skipped). They differ only away from zero, where no verdict turns on it. `r₂` alone, which doubles the residual, is caught by `found_meeting_rows::two_circles_touch_counts_the_height_of_one_over_the_other`, and not by a new row.

**NOTE 5. The author's search places the small conic only at `(r + …, 0)`,** the tip of a large ellipse, never its flat side; aspect stops at 0.3; it runs at `f64` only. "Near its rim" in the body reads wider than that. BY-INSPECTION, sure. My search covers the gap and finds nothing.

**NOTE 6. The counts differ.** 39,498 pairs in the closed tracker row, 39,512 in the body. Probably two seeds. Sure that they differ.

## The claims

1. **Holds.** The identity is exact. A point at distance `r₂` from `c₂` lies on a sphere that holds the second circle, so distance to the sphere never exceeds distance to the circle: `Apart` is sound at any lean. At height `h` over the second's plane, a root's point is about `h` from the circle, to a relative `h²/8r₂²`, and each candidate is re-read on both spans. The farthest point reported was 0.997 of the zero band.
2. **Holds in the search.** Closed and arcs, ends placed on, within 0.04 ε of, or up to 0.1 mm from a crossing, both orders. On the unmodified head:
   - `f64`: 24,437 pairs, 3,720 with two or more sure meetings, 0 short.
   - `Interval`: 2,415 pairs, 361 with two or more, 0 short.
   - Three earlier `f64` runs and two `Interval` runs on the patched build with the head's formula agree, but for two needle pairs in the first. Their crossings were at most 7.3e-9 apart, under the escalation, so one meeting is right. The harness now skips such pairs.
   - Power check: the base's formula gives 240 short of 24,241, all circle-circle, small one first.
3. **Holds.** For `d` in the zero with `along` past the escalation, the first's axis must lie within about 6° of the offset, so the lean is near square. `r₁·sin(lean) ≤ ε` then gives `r₁ ≤ 1.005 ε`. Every point of such a circle is within about 2 ε of every other, so if any point meets, its end is found or left open. With the large one first, `along` is the small centre's height, which `slant` carries. A grid of band-sized circles at leans up to a right angle gave no wrong answer. Its 12 zeros are right: the least distance there is at least 1.2e-8.
4. **Holds.** `level_at` reads the point in the other's own frame and the height plays no part. Draws included needles to aspect 0.01, small circles at the flat side, the tip and elsewhere, both orders: none short but the two rung needles above. I did not tally pairs by kind.
5. **Holds.** 300 boxes about and off the centre, relative half-widths 1e-14 to 0.1, at `Interval` and `Sym<Interval>`, both orders: the same verdicts as the base's formula, only margins differ. Both rows can go red:
   - The tangent row: when the roots are taken through `√` AND `tangent::meeting` stops re-deriving them (NaN). Either alone does not give NaN. Also when that step is not run through `carried`.
   - The box row: when `near` loses its `abs` and is squared as `x * x`, so the root's argument straddles zero.
6. **The page says what the code does. The sweep missed MINOR 2.** I opened some 30 sites in `geom-brep` and `topo`, not all fifty. They want a direction, a distance from an axis, or the whole centre distance (`ring_path::coplanar_apart`, `validate::circles_of`, `end_root`'s rim check, which keeps the height). None else has the fault.
7. **Confirmed.** Red rows, out of the PR's four:

| Mutant | small-circle row | search | tangent, box rows |
|---|---|---|---|
| base's formula | red | red (30/30 seeds) | green |
| `along` in extremes only | red | red (30/30) | green |
| `along` in roots only | **green** | red (24/30) | green |
| sign of `along²` flipped | red | red (30/30) | green |
| divisor `x + r₂`, `2r₂`, `r₂` | green | green | green |
| naive `√ − r₂` | green | green | green |

## Style

Questions exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7, Q8.

- **(matters most) Q5, sure.** `w` means two things. The module page has `w` as all of the offset, `r₁² + |w|²`. In `coplanar_circles` it is shadowed to the part in the plane, and the comment ends "`θ_hi` is the angle of `w`". The function writes the constant as `d² + along²`. A reader checking code against page meets one letter with two values.
- **Q1, likely.** "Which circle's size is one-planeness judged at" is answered separately in `pose::conic_conic` (either swing zero) and `rim_wedge::crossings` (the edge's swing only). MINOR 2 is what that drift costs. I would look at other solvers that choose coplanar or transverse from one side's swing.
- **Q2, likely.** The five-line comment over `past` and `off` is harder to read than the two closures. "How far its square stands past `r₂²` there needs no root, and over that root and `r₂` is how far it stands past `r₂`" took me three readings.
- **Q5, unsure.** "By thousands of the band over the way to its centre" (page and test header): 0.18 mrad over a metre is 180,000 ε. The number that caused the fault is the second-order 16 ε.
- **Q3, sure.** The tangent row's "Red where a meeting's tangent is taken through that root" is true only if `tangent::meeting` changes too. As written it reads as a guard on `pose.rs`.
- **Q7, unsure.** `past` and `off` are close names for a squared and a metric excess.
- Q4, Q6, Q8: nothing found. `angle_spread`'s premise about how `w` is computed still holds.

## Ran, and only read

- **Ran:** the PR's four rows on the head; its search at effort 60 (46,849 answers over 23,658 pairs, none short); 404 `curve_pair` tests on the patched build with the head's formula, all passed (fuzz-named ones skipped); the mutants; my arc, band-size, box and rim rows; `work.py lint`.
- **Only read:** the claim 1 bound, the claim 3 argument, `coplanar_ellipses`, the sweep sites other than `rim_wedge`.
- **Not run:** clippy, the gates, 1e-6 and 1e-12, the full `topo` and `sweep` suites. For those I have only the author's word.
