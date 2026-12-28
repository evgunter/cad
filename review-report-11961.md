# PR 11961 at `6d88ec560a`: a cut curve on a lofted wall is read along itself

**APPROVE-WITH-FIXES.** Every bracket I read holds, and it is far narrower than the
base's. Two costs want mending first: a wall that keeps its chords is charged as if it
did not (m1), and a cut on a knot line of the wall pays its failed try every round
(m2). Base is `c23eb85ea6`. ε is 1e-9 unless said. "Seen" is measured, "read" is not.

## MAJOR

None.

## MINOR

**m1 (seen, sure). The budget does not hold where an image keeps its chords or a wall
is of high degree** (`trimmed.rs`, `cost` in `trimmed_rounds`; `curve.rs:82`, `W_PANEL`).
Once the wall can be read along arcs, every piece is charged `W_ARC` = 330, whatever
reads it. An image past degree 8 has no arc and reads its chord, which is weighed 3,170 on
a (3, 2) wall and 14,780 on a (4, 4) one, and nothing says so.
`review_arc 1 1 9`, a release build, the kernel's own question budget (6.4e7):

| Wall | Base | Head |
|---|---|---|
| (3, 2) | stops at the budget after 9.5 s | 75 s, 8 times |
| (4, 4) | stops at the budget after 14 s | killed at 280 s, not ended |

A panel's price does not know the wall's degree either, where its work goes as
`3p·(3q + 1)`: past round 0 a unit takes 0.5 µs on a (2, 1) wall, 1.8 on (3, 2), 3.0 on
(7, 2) and 4.7 on (7, 4), where the unit is 0.91. PR 10996's walls go to degree 7. I
did not look for a body whose cut has an image past degree 8 on such a wall; a STEP
file can state one.

**m2 (seen, sure). A cut along a knot line of the wall tries its arcs again in every
round**, 256 panels a piece, 42,240 units against a chord's 830 to 14,780.
- In the lane (`review_arc 5090 1`, asked 1e-7): the base answers for 8.3e6 units.
  The head spends 8.6e7 and stops at the wall, an answer lost. At 1e-6 it answers, in
  3.7 s against 0.9.
- In a body (`RV_LEVEL=1 review_cutvol`): a loft of 4 or 5 sections cut level at its
  own knot's height. It answers, 1.3 to 1.7 times slower than the base, and 1.8 to 2.0 at
  ε 1e-11. The same cut 1e-12 off the knot takes 0.6 of the base's time.

An arc that lies on a knot line does so in every round. The PR body says that such a
piece pays for its try, and not that it pays again each round.

**m3 (seen, sure). Nine of my thirteen faults turn no row red**
(`review-11961/faults.py`). Rows: `curve`, `arc_rows`, and those of the `trimmed` lane named
for the rational arm, lunes or knots, 41 in all; the first fault on all 99 of the lane.
- *An image walked backward keeps its arc forward.* No arc row walks one: every
  fixture is `forward: true`. In a body one side of each cut edge does.
- *All that lies beside an arc under 1e-6 is called rounding.* This is claim 3.
- *The arc is left out of the box whose `sup|f|` pays for what lies beside it*, *the
  second-order terms of the swept area are dropped*, *the brackets' widths of the
  image's points are dropped*, *`reach` a thousandth*, *the arc read at its own ends and
  not the walk's*, *the weight not asked positive*: each part of the bound.
- *Arcs cost nothing in a round.*

Red: the lune of a chord-read cell not charged, the same said not to narrow, another
`u` span's cell, `f` at its middle for its sup.

## The seven claims

1. **Holds (seen).** 531 random cuts, up to five rounds each, against exact rational
   splines split at their crossings and integrated at 200 bits: no miss, none unsure. In
   equal parts one span, many, weights to 1e5 apart, 1e-1 to 1e-14 off
   a side, doubled back, looped, cusped by repeated points, dense, degree 1 to 11.
   At 1e-9, 1e-6 and 1.37e-12.
2. **Holds (seen)**, in the same run: knots to full multiplicity both ways, walls of up to
   70 knots, level cuts on a knot line and cuts that weave about one.
3. **Holds (seen).** On 152 cuts read to round 9 on both, no floor of the head is above
   the base's best width. The two that are wider are m2's, at the budget.
   *Read:* `reach` bounds `|G_f|` over the trim's box, and an arc can leave that box. What
   it could miss is 2⁻⁴⁶ of the whole at each crossing, and the area beside such an
   arc is charged at the `sup|f|` of a box that holds it. I found no way to show it.
4. **True of the image, and not of the wall.** An image stored on 4,000 more knots costs
   the same, in one round. The wall's own knots do cost: from none to 128 along `u`,
   one cut asked 1e-5 goes from some 0.13 s to 13 (opt-level 1), and the base from 0.7 to 24,
   where it has no answer. So this is no regression; only the sentence is too wide.
5. **Holds (seen)**, but for the count: `PANELS` is 256 and the PR's body says 128.
6. **Read only.** The lane takes intervals at every scalar, and a dual has none. A loft of
   arcs refuses at `Interval` and `Sym`, so no body showed it.
7. **Holds (read).** The new comparisons pick a route or a floor and decide nothing.

## Cut lofts

`review_cutvol`: circles of 1 to 3 arcs, a D of an arc of 190 to 250°, uneven bulged
arcs, outlines of lines and arcs, in 2 or 3 sections, cut by a plane at any lean, half of
them in a turned pose, against section areas in closed form integrated over the height.
**120 of 120 inside their pads**, 40 at each ε; two stop at the wall at 1.37e-12, as on
the base. Paired at 1e-9, one process at a time: none apart, pads 0.28 of the base's in
the middle, time 0.65 (0.31 to 1.25). By outline: 0.59 to 0.68, but a D 0.96.

So the gain is real and smaller than the body's 3 times on this mix. The body's own
table I did not repeat.

**Rows of `sweep`:** 176 slow rows that cut or measure lofts, each alone, at 1e-9: all
pass, the sign walk's and the budget's among them. The hosted run that the body names
(52184185653) is still pending, and is on `1481944aae`, one commit under the head. The
gate has run no test on this draft: its green tick is over skipped jobs.

**Not run:** `topo`'s other slow rows; `sweep`'s others, and any of them at 1e-6 or
1.37e-12; the merge with PR 10996; STEP, viewer, Python; the lane at a symbol.

### `topo`'s slow rows, run after the verdict

361 of `topo`'s 1,066 slow rows, those whose own text touches a spline, lofted or fitted
wall and measures, cuts or validates it. Each alone, on `6d88ec560a`.

| ε | Rows | Result |
|---|---|---|
| 1e-9 | 361 | 357 pass, 4 red |
| 1e-6 | 98, those that read a volume or a trim | 98 pass |
| 1.37e-12 | the same 98 | 98 pass |

The four red fail on the base with the same words, and each has an open row in
`work/green`: `every_withdrawn_tolerance_stays_withdrawn`, the two of
`review_cleave_nurbs_lane` on the unminted M7-8 cube, and
`a_rigid_map_moves_a_face_minted_near_eps`. Four rows passed only past my limit of 300 s;
the two on walls of degree 13 and 21 at 1.37e-12 take 361 and 366 s here and 360
and 362 on the base.

## Style

Exercised: Q1 to Q8.

- **S1 (sure).** `curve.rs:82`, `W_PANEL`'s doc gives one weight and does not say at which
  degree, where its twin in `series.rs` says "at any degree". That is m1's half.
- **S2 (likely, Q1).** `value` and `bernstein_through` (`curve.rs`) are a de Boor
  evaluation and a Gauss elimination written by hand beside the crate's own spline
  evaluators and `skin`'s solve. I did not find one of the right shape and scalar.
- **S3 (sure, Q2).** Doc lines left long where text was added: `curve.rs` over
  `an_arc_that_does_not_settle_has_no_answer` and
  `an_arcs_bound_holds_what_lies_beside_it`, `trimmed.rs` over
  `the_rational_arm_holds_the_reference_across_charts_and_regions`.
- **S4 (unsure, Q7).** `lune_f` is a field of `TrimCell` that is zero until
  `Polygon::at` fills it, so a cell read before that pays no lune, unseen.

## Files

`review-11961/`: `review_arc.rs` (cuts and their rounds), `arc_oracle.py`,
`pair_arc.py`, `review_cutvol.rs`, `faults.py`.
