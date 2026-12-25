# Review: PR 11080, a loop's view is cut at the ends it is asked for
Frozen head `441e1df6f2`, base `da1eed6f35`. Rows worth keeping: branch `scalar/review-a-views-ends` (`a52fcfdd47`, on the frozen head; one of its two rows is RED on purpose, finding 1).

**Verdict: APPROVE-WITH-FIXES.** The case the PR exists for is right, and it was wrong before. One regression at `f64` and at a dual needs its fix first (finding 1).

## Findings

**1. MAJOR, DEMONSTRATED, sure. A view that starts a rounding below the loop's base knot comes back rational.**
`EndCut::projective` (`crates/geom/src/curves/nurbs/cut.rs:263`) forms a weight as `a * wy + (one - a) * wx`. For unit weights that is exactly 1 when `a` is in [0, 1]. `Insertion::of` reads an end below the domain on the domain's first span, so there `a` is a rounding under zero, and `a + (1 - a)` can be `1 - k ulp`. The view's weights are then e.g. `[0.9999999999999996, 1, 1, ...]`, and `constant_weight()` answers `None`. The old cut ran only inside the domain, so it never did this.
- **Which loops.** Not only odd ones: period 1 with base knot 0, which is what `interpolate` makes. Any start in about (-2^-54, 0) does it, because `s0 + 1` rounds to 1 and is folded onto the base. `0.3 - 0.1*3` is such a number (-5.55e-17). Over 2000 random loops a start, the view was rational at that start in 1118, at -2.8e-17 in 1274, at -1e-17 in 1503 and at -1e-18 in 210.
- **Other periods.** With a base knot that is not 0, an end 1 to 3 ulps under the moved base knot does it. Of 120000 paired views, 289 are rational on the head and were not on the base (294 at a dual); none on the base.
- **What breaks.** `props::loop_area::is_rational` then refuses the closed form. A real `EdgeCurve` on a planar loop from -5.55e-17 has no `loop_vector_area` on the head: `Err(Unimplemented)` for 180 of 200 edges, and for 0 of 200 on the base. That function's own doc says that a door with no quadrature lane (a structural door, a dual) answers with that refusal. By inspection, `edge_nurbs::edge_piece` (`edge_nurbs.rs:3114`) also falls back to the whole net, and `NurbsCurve3`'s speed bounds take the quotient arm.
- **Row.** `a_view_that_starts_a_rounding_below_the_base_knot_keeps_unit_weights`, on the review branch, red on the head.
- **A candidate fix I ran.** `let w = T::homogeneous_step(wx, wy, a);`. The row is then green with the other `periodic_nurbs` rows, the 120000 views hold no rational one, and the hash of claim 3 is unmoved. It costs the bit identity with `split_at` on nets whose weights are NOT one (9305 of 15000 differ), which no caller of `between` has today, but which matters if finding 3 is taken up.

**2. MINOR, DEMONSTRATED, sure. At `Sym` a view's end poles can lose a proof, and cost more.**
The poles were rational constants and are now cubics in the end's expression. I took a loop in the plane z = x/2 and asked whether each pole is proved on the plane (`proves_zero`), with an end that is a sum of n unknowns:

| n | proved, base | proved, head | cut and asks, base | head |
|---|---|---|---|---|
| 1 | 7/9 | 7/9 | 2 ms | 3 to 8 ms |
| 8 | 7/9 | 7/9 | 2 ms | 28 to 31 ms |
| 16 | 7/9 | 5/9 | 2 ms | 120 ms |

The session's budget makes no difference ((64, 8) and (4096, 32) agree); I take the ask's own budget to be the limit (likely). This is right in principle, the old constants having denied that the end moves, but it is the direction that the PR body does not name. I did not count it on a document. The `Sym` timings that the body still owes should also count decisions, not only seconds.

**3. MINOR, DEMONSTRATED, sure. There are now two implementations of one split** (claim 6 has the work).

**4. NOTE, DEMONSTRATED, sure. The multiplicity machinery in `cut.rs` changes no bit I could find.**
With `copies` answering 0 always (so `have` is 0 and a knot at the end is always left out), these are identical: 17388 views' bits inside the two turns at `f64` and at `Interval`, all 120000 outcomes, and `between` against `split_at` on 30000 nets of degree 1 to 6 with repeated knots. The PR's own rows do not pin it either: with `one_quantity` false everywhere the only row that goes red is `a_view_reads_the_loops_speeds_on_the_spans_it_does_not_cut`, through the whole-turn return of the held opening. So `have`, `copies` and most of `one_quantity`'s argument could go, leaving one rule: a knot at the end's place is left out. I did not compare expressions at `Sym` under that mutant.

**5. NOTE, DEMONSTRATED, sure. `UnboundedAtEnclosure` in `EndCut::enclosure` is unpinned**: dropping it leaves all 115 `periodic_nurbs`, `cover` and `places` rows green.

**6. NOTE, DEMONSTRATED, sure. One view in 120000 refuses at `Interval` that did not**: period not exact, 5 turns back, start at the base knot's own `f64` sum. The other way, 1157 views that refused now stand.

## Claims

1. **A view is the loop: held.** 4000 random loops of 3 to 11 knots, with knots, period AND poles moving at random, against a reading of my own (the blossom of the cyclic data, not the kernel's openings). 11 kinds of end (free; at a knot, low, high and both; 1 to 3 ulps either side; both ends in one span; 1e-7 apart; the base turn), 6 turn counts from -7 to 50, half run back. Worst point 2.2e-13; worst motion 5e-11, or 1.1e-8 at the 1e-7 span, where that is the conditioning. The base is off by O(1) and up to 510 in motion on the same draws. `C'` is wrong by O(1) inside a sliver span an ulp wide, on both trees, as the module docs say; so is its motion. The type has no weights, so that part does not arise.
2. **Third derivative: held for curves, by inspection (likely).** I found no curve reader of a third derivative; the `ders3` readers are of surfaces. A step past the view's end reads the end span's polynomial, as it did on the base.
3. **Inside the two turns nothing moves by a bit: held.** One hash on both trees over 17388 views each at `f64` and `Interval`, refusals included, ends an ulp beside knots included. **At `Sym`** an end inside the two turns WAS the literal of its value, a constant even for an end that was computed; whole turns off it was an unknown of its own. Now it is the caller's expression in both, proved equal to it. So `d0 - t0` at a reader (the iso domain check in `pcurve_cache.rs`) can now be proved zero, where it was left to the number; `d1 - d0` in `param_rate_gate` and the span meter is an expression where it was a constant or an unknown. By inspection I found no reader that a proof could mislead. The losing direction is finding 2.
4. **`one_quantity`: held, with two edges.** At `Interval` a moved knot that is a box is never the end, so it is left out, which is safe. At a dual it is never true (a mutant that takes the value alone turns 4 rows red). At `Sym` outside a session nothing is proved, so the knot is left out, safe too. The other mistake is possible (by inspection, unsure): `touches` runs first, so an end that is the knot BY EXPRESSION but whose number was associated otherwise and is an ulp off keeps an interior knot whose span is zero by expression. The base did the same by value.
5. **The far-knot ratio: held.** It runs only for a last end with the knot above it at its place and not one quantity with it: at a dual always there, at `Interval` for an end inside a moved box, at `Sym` where unproved, at `f64` never (there `touches` is equality). Dropping it turns one row red (`at_a_dual_the_base_turn_moves_with_its_ends`).
6. **Two implementations: yes, and `split_at` can be `between`.** `split_at(u)` against `between(lo, u)` and `between(u, hi)`, 30000 random nets, degree 1 to 6, repeated knots: bit for bit the same at `f64`, `Dual` (value channel) and polynomial `Interval`, weights not one included. The one difference is a rational net at `Interval` (2022 of 15000; both refuse the rest). My reading, unchecked, is a knot already at full multiplicity, where `split_at` copies and `between` goes through `(w P)/w`. To replace it: `cut.rs` made generic over the 2D and 3D curve (it is 3D only, `split_at` is in the `nurbs_curve!` macro), the full-multiplicity case copied, and `split_at`'s typed refusals kept (`u` outside the domain, a knot held as a box, `WeightCollapse`). I judge that S to M, and the plan stays for `insert_knot`, `refine_knots` and removal, so what goes is `split_multiplicity` and `split_knots`, not the plan. It would also take `inserted` off the split's path, the owed `from_f64` of INLANE's row. I found no `split_at` on `NurbsSurface`. **Owes a tracker row**: neither the PR body nor the row schedules it.
7. **The stored reading ends at the vertex: held, and it is what the PR fixes.** `EdgeCurve::<Dual64>::attach` on a loop, periods 1 and 0.7, 0, 1, 3 and -5 turns, both senses, ends moving at 0.9 and -1.7. Head: the end knots carry 0.9 and -1.7, and the end poles are the vertices with a tangent within 4.3e-14. Base: the end knots stand still, and the end poles miss the vertices' motion by 9 to 26. **A correction to the brief's premise:** a reader that evaluates the view at the edge's own moving parameter was right on the base too (off by at most 1.6e-13), and so was the area's rate (it matches a central difference to about 2e-9 on both trees). What was wrong is what reads the end knots or poles. `offset_axial` clones the view as the new carrier and evaluates it at parameters, by inspection; I ran neither it nor `replace_face` at a dual. The PR has no row for an edge; the review branch adds one, green on the head: `the_reading_of_an_edge_on_a_loop_ends_at_its_vertices`.
8. **The memo: held, by inspection and by the PR's row.** `sharing_speeds` hands over a cell only where the whole window (knots, weights, poles) is the same value for value, so a moved window is never served. A rational view (finding 1) shares nothing.
9. **Refusals: held but for finding 6.** `f64`, 120000 paired views, periods 1, 0.7 and random, to 3000 turns, ends 0 to 3 ulps off a knot: none refuses that stood, 338 stand that refused. `Interval`: 1157 gained, 1 lost. A second sweep to 100000 turns agrees in its totals. `Sym` was tried on one loop only: `Sym<Interval>` 5 turns off refuses on both trees. `clamped_view` and `between` read no ε, so I did not repeat this at three tolerances.
10. **The time: better everywhere.** Release build, best of 5, microseconds a view, base then head (a third line of each, 7 turns off, refuses at `Interval` on both trees):

| loop, span | `f64` | `Interval` | `Dual` |
|---|---|---|---|
| 11 knots, [0.131, 0.913] | 20.6, 3.8 | 57.2, 34.6 | 20.5, 2.8 |
| 11 knots, [7.131, 7.913] | 22.6, 3.9 | refuses | 23.0, 3.2 |
| 500 knots, [0.131, 0.913] | 334, 102 | 1197, 753 | 367, 53 |
| 500 knots, [0.131, 0.151] | 297, 26 | 785, 312 | 371, 30 |

## Style
Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. The first two matter most.

- **(Q1, sure) The second split**, finding 3. `cut.rs`'s own words, "on the terms of the curve's knot operations (`PlanChain`)", are the sign: `EndCut`'s two halves repeat `PlanChain`'s, the unbounded-enclosure check and its comment included.
- **(Q7, sure) `have`, `copies` and `one_quantity`** carry a distinction that makes no difference to a pole (finding 4), and "An end at a knot" is the longest argument in the module.
- **(Q1, sure) `below` in `cut.rs:103` and `proved_below` in `nurbs.rs:233`** are one function but for `<` and `<=`, in sibling modules, and neither names the other.
- **(Q2, likely) One rule is told three times**: that a knot at an end's place stays outside, in the header of `cut.rs`, in "A view that ends beside a knot" in `periodic_nurbs.rs`, and in the doc of `clamped_view`. The second gives the C² reason, the first "that side's polynomial"; neither points to the other.
- **(Q4, sure) Docs of rows that tell the old cut.** `at_a_dual_a_clamped_view_reads_the_loops_derivative_wherever_it_is_cut` says that a view is "cut at the `f64` values of a span's ends", and that for an edge whose end moves the view's end knot "stays the cut's value and does not move with it". That is what this PR ends; it is true in the row only because the row asks with constants. "Restated" also survives in `a_clamped_view_is_the_curve_over_its_span`, `a_whole_turn_from_a_knots_second_turn_copy_reads` and `at_a_dual_a_whole_turns_shift_moves_with_the_period`.
- **(Q2, sure) "A `u` past the domain by a rounding is read on the domain's own span at that side"** (`Insertion::of`) states the case of finding 1 and stops before its consequence, a ratio outside [0, 1]. No row had it.
- **(Q3, likely) `a_view_inside_the_two_turns_is_the_split_opening_to_the_bit`** is a good row, but its starts at breaks do not test the knot's copies, as its text suggests: it stays green with `one_quantity` always false.
- **(Q7, unsure) `between` drops the reason.** `clamped_view` maps every `KnotAlgebraError` to `Insertion { at: s0 }`, so a refusal at the far end, or at an interior box knot, names the start. The field's doc admits it.
- **(Q1, unsure) A third `turn_from`**: `PeriodicNurbs3::turn_from` in `places.rs` returns a view, `Period::turn_from` a count, `injective::turn_from` a window.

## What I executed
- Both trees built apart, probes shared by both: random loops at a dual, paired outcomes, the bit hash, `Sym` ends, weights and plane proofs, times, `split_at` against `between`, and an edge at a dual with its area.
- The 115 `periodic_nurbs`, `cover` and `places` rows on the head: green.
- 7 variants of the head on those 115 rows. Red: the far-knot arm dropped (1 row), a knot's value alone taken for the end (4), `one_quantity` never true (1), the box-knot refusal dropped (1), the base turn's arm dropped (1). Green: `UnboundedAtEnclosure` dropped (finding 5), and the candidate fix of finding 1, as it should be. An eighth, `copies` always 0, ran against the probes only.
- `work.py lint`: ok.

**Not run:** the fast sets of `geom-brep`, `topo` and `sweep`, the gates, clippy, other tolerances; `replace_face` and `offset_axial` at a dual; a document at `Sym`; the PR body's own table. I looked up no hosted run. The body says that its own long runs are still to come, so merging waits on those too.

## Deviations
- Disclosed: a moved interior knot that is a box still refuses at `Interval`. As before; no follow-up is named in the body, and at 5 turns or more it refuses most views (about 93% at 7 turns, period 1). It owes a row if none exists; I did not search for one.
- Disclosed: a far end an ulp from a knot's copy keeps the sliver. As before.
- Silent: findings 1, 2 and 3.
