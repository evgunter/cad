Review report, PR 12159

# Review report, PR 12159

**Verdict: APPROVE-WITH-FIXES.** I found no wrong certificate, by reading or by search. The fixes are two sets of false or stale text and one undisclosed loss; no kernel change is needed.

**Setup.** Head d2ad1544, `topo` lib tests at opt 1. I ported the merge base's reader (`rim_cylinder_read`, old `beyond_a_rim`) into the scratch build behind a run-time switch, so "base" below means that reader inside this head. It was not a build of the merge base.

## What I tried to falsify

**Oracle (8, 3, 2, 4).**
- Written after I had read the diff, its rows included, so not blind as you asked. The overlap is measured on the curves by code of its own.
- Pairs of lines, circles and ellipses, sizes 0.01 to 100, one edge or two arcs, either side. Rims moved up to 1.5 ε and turned up to a 1.6 ε dip, posed off the axes, at 1e-9, 1e-6 and 1.37e-12.

| Cells | Asked | Overlap past ε | Certified | Wrong |
|---|---|---|---|---|
| At the touch | 12,529 | 4,605 | 2,528 | 0 |
| Beside it | about 12,000 | 2,361 | 4,922 | 0 |

The deepest pair certified overlaps by 0.998 ε. The oracle can fail: dropping either face's `past` gives 7 wrong certificates in 464 touch cells, and dropping `leaves_across` gives 44 in 438 cells beside it.

**1. The choice of surface.** Holds. With the bend's sign reversed, the bend scaled by 1.7, or the ray turned by 1e-5, the oracle finds only refusals. Swapped faces always agree (asserted in every ask). By reading, taking the first of several ties can only refuse.

**2 and 4. The part of the cell read.** By inspection, `present_curved` grows the rectangle to hold the curve over all its columns. It admits another edge only where that edge is decided onto the face's side. So `ψ` over `c.t` plus one sign across bounds the whole part. A rim run on into another edge is not read.

**4. The lemma.** Holds for both surfaces, after division by `gradient_norm`.

**5. Two planes.** Tilts of 1e-10 to 2.5 rad about the tangent and about the normal, all four side choices: every certificate was right.

**6. Ties.** `rims_parted` meets the duty stated on `held_on`: each face has one rim at the vertex and both are read off the same `ψ`. Dropping the tie turns three rows red.

## Findings

**MINOR 1. The new reader refuses pairs that the base certifies, and the body does not say so.** Sure, demonstrated.
- In six runs with exact circles, 87 cells that the base certifies are refused here. In the three runs I broke down, 11 of the touch cells had both rims within ε of the vertex.
- Three of these, still refused in a cell 0.003 of the smaller rim's size:
- circles of 1.790075 and 1.790049 at ε = 1e-6: overlap 0.73 ε;
- circles of 0.003906 and 0.003881 at 1e-6: no overlap;
- an ellipse and a circle of about 70 at 1e-9: the faces stand 1.0 ε apart.
- Likely cause: the surface goes through the stored vertex along one edge's own ray (`tied_vertex.rs:607`, `ray: x.dir`). Offsets and headings that the two rims share are therefore charged as overlap.
- Exact circles at rest or turned are refused in some wide cells (0.3 to 0.95 of the radius): 21 of 1,296 lost, 36 won. The walk splits past those. All 30 disc-in-hole bodies I walked embed with both readers (ratios 0.05 to 0.99999, one or two arcs, up to 1e3 from the origin).
- The body's "every pair they certified in the rows" is literally true. It should add that pairs moved within ε can be lost.

**MINOR 2. A row claims a red that does not happen.** `injective.rs:46257`. Sure, demonstrated.
- `two_rims_that_touch_are_parted_by_a_surface_between_them` says it is red if "the sides are not asked to be opposite".
- With `a.side == flip(b.side)` (`:27441`) removed, all 14 rows I ran stay green, and the oracle's counts do not change.
- The two `held_on` calls already imply it, since one tie is read from both ends. The neighbouring row says so honestly; this one does not.
- The same row's "rim used twice" case does not exercise its guard either: without `uses.len() != 1` (`:27365`) it is still green.

**MINOR 3. Stale text about the removed cylinder.** Sure, by inspection.
- `injective.rs:462`: the module header still says that "a rim's cylinder" concedes one distance, ten lines above the bullet that replaced it.
- `tied_vertex/across_rows.rs:1726`: "Red if the side a rim's cylinder reads either face on is taken". The PR edited the next row's comment and missed this one.

**NOTE 4. The cost is not a uniform 6 to 7 %.** Sure, demonstrated. The body compares against "with the own cylinder". Against the base's reader alone:

| Disc | Base splits | Head splits | Change |
|---|---|---|---|
| 0.99 of its hole, at rest | 221 | 185 | −16 % |
| 0.5, turned off the axes | 115 | 172 | +50 % |
| 0.5, turned, two arcs | 129 | 191 | +48 % |

**NOTE 5. "The pair refuses as before" is right for a corner or a run-on at the vertex.** Sure, demonstrated. I expected a regression there and found none. A drum beside a square or leaning block corner, and a drum in a hole whose arc runs into a line, are refused by both readers after 3,000 to 7,000 splits.

## 9. Rows and mutants (1e-9)

| Mutant | Red rows, of 14 |
|---|---|
| either face's `past` dropped | 1 (the one-ε row) |
| both faces on one side | **0** |
| tie not asked | 3 |
| `leaves_across` not compared beside the touch | 3 |
| plane alone | 10 |
| cylinder alone | 3 |
| the base's reader | 5 |

**Removed cases.** The rim off its cylinder has no counterpart now. A clearance that pays for no dip is still asked, in `a_touchs_places_and_depths_are_one_distance_within_eps`. The third edge at the vertex is still asked.

## 10. The body

- Confirmed: `a_pinch_on_one_point_key_is_told_by_its_tie` is red at 1.37e-12 with either reader. The other 42 rows of the 43 I ran pass there, and all 43 pass at 1e-6.
- My search agrees with the uncommitted one that it reports.
- `work.py lint` passes.

## Ratings

- **Idiom and structure: 4.** One stored surface, read from both sides by one function, replaces a one-sided special case. Two helpers are rebuilt locally.
- **Test quality: 4.** Every other mutant asked goes red, and the four-term row is sharp. One claimed red is false.
- **Honesty of docs and comments: 4.** The limits, the reds and what was not run are stated plainly. Marked down for findings 1 to 3.

## Style

The first two matter most.

- **Q1, a second meet of two enclosures** (`injective.rs:13839`). Sure. `trig_about_middle` intersects two enclosures by hand. `meet` (`:25214`) and `shared_part` do that, and `meet`'s doc calls itself "the one meet of" its callers. The hand-written one also skips `meet`'s debug assertion that two enclosures of one value overlap, so a defect in the Taylor form would not show there.
- **Q1, order two along a straight side** (`:27383`). Likely. `straight_side` repeats `bends_to` (`:26648`) and the `Zero::Point` arm of `tangent_at`, with a different place on the side. That makes three spellings of "rate at the place, bend over the side, then `past_from`".
- **Q1, lifting a point** (`:27315`). Sure. The closure `point` is also written at `:32711`. `lift` exists for vectors only, so I would look for more copies.
- **Q2, a redundant condition** (`:27441`). Sure. The opposite-sides check is implied by the ties, and nothing in the code says so. A reader will take it for load-bearing.
- **Q4, sweep the class.** Likely. The stale text in finding 3 survives because the prose says "a rim's cylinder" and not `rim_cylinder`. Search for the phrase.
- **Q6, a disclosure with no row.** Likely. The loss in finding 1 has no tracker row.
- **Q7, two arms with one body** (`:27371`). Unsure. In `rim_off`, the `Zero::Curve` and `Zero::Point` arms are the same call.
- **Q7, layout.** Sure. The doc line at `:763` and the comment at `:29427` were left badly wrapped by the edit.

I exercised Q1, Q2, Q3, Q4, Q6 and Q7, and Q5 and Q8 in part.

## Not checked

- No `sweep` test was built or run: the tangent unions, the ellipse-rim unions (16 of 20) and the four reds called the gate's are unverified.
- The merge base was not built.
- The `topo` fast set, clippy, the gate scripts, the nextest list and the libm count were not run or checked.
- Two mutants were not tried: a third edge admitted at the vertex, and a tie whose parting is within the band.

