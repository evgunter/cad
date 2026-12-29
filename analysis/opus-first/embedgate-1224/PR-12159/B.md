# Review report, PR 12159

**Verdict: NOT-MERGEABLE-AS-IS.** I found no wrong certificate. But the PR refuses a class of valid bodies that the merge base embeds, and its text says or implies otherwise. Either read the shape again, or state the loss and file it.

"Base" is a4e61df7f2b. All runs are my own builds of both commits.

## Findings

**MAJOR 1. A disc touching a rim made of two smoothly joined arcs is now refused.** `crates/topo/src/injective.rs:27360`. Sure, demonstrated.
- `rim_off` accepts two edges at the vertex only if both are straight or `one_conic` holds. The old reading asked that of the circle's face alone and read the other face arc by arc (`curve_bends_to`).
- **Cells:** a disc in, or beside, a rim of radii 1.25/2 or 0.8/2 certifies on base in cells of 0.3 down to 1e-4. The head certifies none of them.
- **Bodies:** a block's top carries an imprint of two arcs meeting smoothly at the touch, closed by a chord. A drum of radius 0.15 stands inside, touching there. The second radius was 1, 2, 0.7 or 5, at rest and turned.
- Base embeds 8 of 8 at 1e-9, 1e-6 and 1.37e-12.
- The head refuses 8 of 8 at each ε (`Uncertified`, `Departure`, at the vertex).
- The radius-1 case is one circle stated as two arcs with different seams. So `one_conic` probably fails on the restatement alone (not traced).
- I built these with Euler operators and asked only the plane pair. I did not find a user Boolean that produces one.
- **What the text says:**
- The PR body lists unread shapes and says "the pair refuses as before". This shape is not listed, and it did not refuse before.
- `work/embedgate/two-faces-tangent-to-a-plane-through-their-vertex-have-no-separator.md:32` says the new surface "reads the same pairs". It does not.

**MINOR 2. A heading error is charged twice.** `injective.rs:27301`. Sure, demonstrated on `rims_parted` alone.
- Tier 3's tie ray is the first edge's own heading, not halfway between the two. All the relative heading then falls on the other rim, which bends off the surface by only half the difference.
- With a circle against a circle or a line, the head stops certifying at 0.50 ε of measured overlap. Base went to 1.00 ε. With the ray halfway, the head reaches 0.90 to 0.999 ε.
- This is safe, but a loss. It only shows at a short extent, because otherwise the turned edge no longer counts as tangent.
- The row's comment at `:46355` uses the doubled formula without saying so.

**MINOR 3. Rows whose "Red if" cannot happen.** Sure, demonstrated with mutants on 14 rows at 1e-9.
- `the_surfaces_between_two_rims_are_one_list_either_face_first` (`:46458`) says it is red if the list is read off the face asked first. With the key ordering removed it stays green, because the two fixtures share one plane and the bends' sum commutes.
- `two_rims_that_touch_are_parted…` (`:46258`) claims red if the sides are not asked to be opposite, or if an edge at the vertex is not asked about. Both mutants stay green. So `rim_off`'s edge guard, the line behind MAJOR 1, is pinned by no row.
- `:45866` claims red if the vertex is not asked to be tied. Dropping `tied_at` stays green, since `between_rims` needs a tie anyway.

**MINOR 4. The split count is stale and has the wrong sign.** Demonstrated.
- The body says 6 to 7 % more splits (201 against 187, 253 against 239), counted before its last two merges.
- At this head against its merge base I count fewer, except at 0.5:

| Disc / hole | Base | Head |
|---|---|---|
| 0.5 | 45 | 47 |
| 0.9 | 211 | 185 |
| 0.99 and 0.999 | 221 | 185 |
| 0.99, two arcs | 271 | 239 |

**NOTE 5. Stale prose.** `injective.rs:462` still names "a rim's cylinder" as a conceding reading. So does the "Red if" at `tied_vertex/across_rows.rs:1726`. Sure, inspection.

**NOTE 6. A few wide cells are lost.** With a disc half its hole's radius, turned off the axes, some cells of 0.3 radius certify on base and not here. Cells of 0.05 agree on both. Demonstrated.

## The claims

1. **A bad choice never certifies: holds.** Tried with wrong rays, a junk tie placed first, and both face orders. No answer depended on the order. The bend's sign was not perturbed on its own.
2. **At the touch: holds.** The reading covers the whole presented rectangle. A corner with one side along the tangent is refused on base and head alike.
3. **One ε: holds.** Places and headings of both faces, plus the vertex's own offset, were drawn together.
4. **Beside the touch: holds.** The value compared is a true distance for the plane and for the cylinder. Extra rim in the rectangle only lowers the bound.
5. **Two planes: holds for this reading.** Asked alone, it certified 1,104 tilted pairs, the deepest at 0.98 ε. The whole departure arm certifies some pairs whose in-plane overlap is larger. At 1e-6 on one seed, base gives the same 5,140 flagged samples, so they are not this PR's.
6. **Ties: the caller meets the duty.** Both faces' edges are asked, and no tie or one ray's tie refuses. A tie within the band refuses in the PR's row, which I reran.
7. **What the cylinder certified: not all of it is kept.** See MAJOR 1, MINOR 2 and NOTE 6. Discs of ratio 0.5 to 0.9999, radius 0.01 to 100, up to 1e4 from the origin, otherwise match base in the cells asked at 1e-9.
8. **Oracle.** It covers lines, circles and ellipses of 0.01 to 100, one or two arcs, posed, with overlap measured on the curves at all three ε. I wrote it after seeing the PR's rows, not before as the brief asked.

| | Overlap past ε | Of those certified | Certified at the touch | Certified beside it, none overlapping |
|---|---|---|---|---|
| Whole departure arm | 6,278 | 0 | 3,920 (deepest 0.998 ε) | 7,038 |
| `rims_parted` alone, short extent | 1,618 | 0 | 1,674 (deepest 0.934 ε) | 1,854 |

 Most of the second row's "beside" cells use the same seeds at the three ε.

9. **Mutants that go red as they should:** one face's `past` left out, ties not asked, `leaves_across` not compared, the plane alone, the cylinder alone, sines not levered. Asking only one face's ties stays green.
 - **Removed cases:** the rim stored off its image has no direct successor, though places are now asked per face. A clearance that pays for no dip is still asked.
10. **The body's claims:** its list of what was not run reads as honest. I did not rerun its reds or its search.

## Ratings

- **Idiom and structure: 4.** One symmetric reading replaces an asymmetric one, and `one_epsilon` stays the single home of the sum.
- **Test quality: 3.** The four-term ε row is excellent. Three rows claim reds they cannot give, and the lost shape has no row.
- **Honesty of docs and comments: 3.** Soundness and unrun work are stated plainly. "Refuses as before", "the same pairs" and the split count are wrong.

## Style

- **Q1, likely.** `straight_side` (`injective.rs:27383`) repeats the place, rate, bend, dip and `past_from` sequence of `curve_bends_to` and `tangent_at`. A change to how a dip is charged must now be made in three places.
- **Q2, sure. Matters most.** `held_on` says its duty "is the caller's to hold, and is not checked here". `rims_parted` does hold it, but only in prose.
- **Q3, sure.** See MINOR 3. The class is "Red if" lists written from intent and not from a mutant. I would sweep the other new rows.
- **Q4, sure.** See NOTE 5 and the tracker line in MAJOR 1.
- **Q6, sure.** The split count rests on a measurement nothing retakes, and it had already gone stale. The narrowing in MAJOR 1 is neither disclosed nor filed.
- **Q7, unsure.** Asking both faces for one conic is stronger than the proof seems to need, since `tangent_at` already reads a run's next arc. `between_rims` also builds its list afresh for every piece pair and cell.
- **Q5 and Q8:** nothing to report.

## Not checked

- The `sweep` tests and the full `topo` sets.
- The Booleans the PR newly builds, and its reds attributed to the gate.
- Clippy, the gate scripts, timings and the merge-6 notes.
- Whether the two README clauses were ever ratified.
- The mutants at 1e-6 and 1.37e-12.

