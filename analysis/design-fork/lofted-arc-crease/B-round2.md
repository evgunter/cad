# Round 2, B: hold the one form, and lift the reader's ceiling

**Position (likely): the converged form stands, for every number of sections.** A loft's wall interpolates corresponding points, and an arc is one wall. The refusal above u-degree 11 comes from how one reader does its arithmetic, and that can be fixed. There should be no second form past some count. If the fix or its running time fails, change the form for *every* loft, never for the sixth section.

Terms: `n` is the number of *distinct* weight functions among a wall's sections, so sections with equal sub-arc angles count once. The *point form* is the converged one. The *quartic* is my earlier degree-4 form, whose body depends slightly on the weights.

## 1. What moved

**Firmer**
- *One wall, not one per sub-arc.* With the cuts kept, 60°/170°/110° finishes but the embedding check refuses it at all three ε, and 300°/200°/340° had not finished after 90 s. One wall passes both. My round-1 fallback "keep the cuts if wide walls fail" is dead.
- *The wide wall itself.* It finishes, is embedded and meshes at 200°, 340° and 360°.
- *A gain neither of us named (sure, by reading):* in the point form the weight varies only around the section, never along the loft. The mass reader has an exact arm for exactly that case (`props/quad/rational.rs`, "the `w`-uniform-in-v arm"). The quartic's weights vary along the loft whenever the arcs differ, so it cannot use it.

**Wrong in my round 1**
- I gave the ceiling as degree 18. That is `patch_bound`'s. The mass reader stops first, above 11.
- I said straight sections add nothing. They add one degree (question 4).
- I put end-weight scaling forward as enough for the quartic fallback. For a spline whose two end weights differ, one scale cannot set both to 1, so its strut can still part from its neighbour's (sure, algebra).

**Weaker:** speed. At degree 7, about three differing arcs, a cap-rim Boolean takes 4.8 times today's and mass after it 7.7 times. That is a real property of the form and Ev should see it.

## 2. A loft through six or more differing arcs

**It should build the same wall as a loft through five: the point form, at whatever degree that takes.**

A switch to the quartic at the sixth would show the author this:
- Adding a section changes the surface for a reason that has nothing to do with that section. On top of the change it asks for, the whole wall moves by the distance between the two forms: 0.006 at matching points on 60°/170°/110° (probe), and 0.047 on 20°/340°/100° in my model.
- **The switch would hang on an equality.** `n` counts distinct angles. Editing one arc from 100.001° to 100° so that it equals another takes `n` from six to five, and the wall jumps. In the point form the same edit changes the degree and moves the wall only by the edit.
- That is the fault that made me choose points: the body would depend on a count inside the kernel and not on what the author wrote (`[intrinsic.contingent]`). Two forms do not square with it.

**No exact form avoids the growth (likely).** An arc's weight function has a pair of complex roots fixed by its sub-arc angle. The parameter changes that keep the ends and the degree cannot bring two different angles to one pair, so the common weight gains two degrees for each new angle. A bounded degree has to give something up:

| Alternative | What it gives up |
|---|---|
| Quartic for every loft | the principle, and spline struts can part |
| Each stretch reads only its nearest sections | the global smooth interpolation, and it cuts the wall at every section |
| Fit a wall of fixed degree | exactness: `skin.rs` promises no approximation |
| Refuse at six | an ordinary part, for a reader's sake |

## 3. The ceiling belongs to a reader, not to the design (sure, by reading; the fix is not run)

- `cells.rs` builds `cell_measure_quotients` and refuses when it answers `None`. The bound there reads the flux's second derivative over the *fifth power* of the weight, so its Bernstein products have degree `5·max(p, q)`.
- `product` in `derivative.rs` takes its binomials from `binomial_row`, which stops at row 56, the last whose entries are all exact `f64`s (`pieces.rs`).
- **Exactness is a convenience there, not what makes the bound sound.** The certified lane runs in `Interval`. A binomial that is not exact can enter as the interval that encloses it, and the result still encloses the truth. The probe is right that the constant cannot simply be raised, since a rounded point would be unsound. The enclosure is the correct change.
- **The accuracy cost is negligible in my model.** I formed the fifth power of random positive weights in plain `f64` with rounded binomials, against exact rationals. At `p` = 13, 21 and 25 (product degrees 65 to 125) the worst relative error was 6·10⁻¹⁶. This covers the denominator only; the numerator has cancellation and must be measured in the kernel.

**The right state of the reader:** exact binomials up to row 56 as today, and enclosing intervals past it. A table built by Pascal's rule in `Interval` has no last row that matters. (`binomial()` itself is stated only to row 125, which is `p` = 25.) The same change serves the readers that stop at `3p`: `patch_bound` and `mesh/chords.rs`. `compose.rs` answers `NaN` past row 56 and should take the same table.

**What this does not settle:** speed at high degree, and whether another reader stops next. Nothing past degree 11 has got beyond the finish. The combined weight also dips as arcs are added, which loosens bounds: to 0.42 for ten arcs of 40°–90°, 0.20 for ten of 100°–180°, and 0.012 for ten of 200°–340° (model).

**Order matters.** Six sections of differing arcs that are all under 95.6° have no seam today, so I expect they build today (not run). Under the point form they would refuse until this is fixed. So the reader change lands *before* the form.

## 4. Does a straight section add to the degree?

**The probe is right about the degree and I was wrong; it does not add to the weight.** A line's weight is the constant 1, so the common weight is unchanged. But its points are degree 1, and written over a common weight of degree `2n` they need degree `2n + 1`. An arc's own weight cancels against the common one, so it needs only `2n`.

Checked in my model:

| Sections | Degree | With a straight section added |
|---|---|---|
| 90°, 200° | 5 | 6 |
| 90°, 200°, 120° | 7 | 8 |
| 60°, 70°, 80° (no joints) | 6 | 7 |

The rule: **degree = the common weight's degree, plus the most by which any section's points exceed its own weight in degree, plus 1 if the wall has a sub-arc joint.** The excess is 0 for an arc, 1 for a line and `d` for a polynomial spline of degree `d`. It is a maximum, so many straight sections cost the same as one. With a line and a joint, today's ceiling of 11 is reached at `n` = 4, not 5.

## 5. For Ev

1. **Is a loft's wall the interpolation of the sections' corresponding points, so that nothing about how the kernel writes a section can move it?** I recommend yes (sure on the principle, likely on bearing the cost). State the price beside it: about two degrees for each differing arc, with Booleans several times slower at three to five of them.
2. **Is a lofted arc one wall, however wide?** I recommend yes (likely, firmer than before). It keeps the PR 5913 rule and drops the four-walled circle.

Do not ask Ev about the ceiling or a second form. The first is a reader's repair, and the second I would not offer.

**Owed before the form lands, as rows of their own**
- The binomial enclosure, with a run at six and at ten differing arcs. This is the smallest probe that could still overturn my position.
- Mass of a spline face with a hole in it (`RingOnCurvedFace`). The gap is there today, but one wall makes the 340° and pinned Booleans regress, so I would build it first.
- The pinned body's volume of 1.088 ± 20.7 after a cap-rim cut. It is specific to the wide wall and its cause is unknown.
- The mesher's split-rim rule, which guards creases that the new wall does not have, and a full-turn wall over several slabs.

**If six arcs are unbearably slow once the ceiling is lifted,** the choice to bring back is the quartic for *every* loft against the point form for every loft, with rational splines needing an answer of their own under the quartic.

Not checked: any kernel run of my own. Model: `r3.py` in `/tmp/claude-0/s/048966761900/scratchpad/d2a`.
