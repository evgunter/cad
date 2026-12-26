# Designer A, round 2

## 1. Where we agree

Relations and dimensions are stored; no solved number is. W1–W9 as written goes, except for mates and whatever no closed form orders. Dimensions are ordinary variables. Names are minted ids that a re-solve does not touch. The structural graph is read without floats. Unfixed and over-fixed sketches refuse, the latter naming the whole set. A rebuild never writes back. G2's separate document goes. ezpz is not in `build`. An editor action turns "unfixed" into something written down.

**Four differences:**

- **D1.** Is an outline stated by relations the same steps with some numbers left to the relations, or a second written form with its own pieces and loops?
- **D2.** Is a sketch that closed forms cannot order built, or refused?
- **D3.** Is the choice between solutions read from the person's drawing, or written as a side on each relation?
- **D4.** Is a leftover number held as "where I drew it", or pinned as an ordinary dimension?

## 2. The differences

**D1. One form or two. I hold: one.** B's argument is that steps tie the order of drawing to the order of determination. That is true of steps alone. It is not true once a number may be sketched, because a relation reads any piece, earlier or later: the steps then say only what joins what. So B's reason for a second form is met without it, and the second form has costs B's report does not address:

- A profile already drawn in steps cannot take its first relation without being converted, and its pieces go from "step and role" names to piece ids, so every selection on them has to be carried across.
- It needs its own account of what steps have: fillets, repeated runs, text, ellipse arcs, loops read off a face. B lists points, lines and arcs. A rounded corner dimensioned to its sharp corner needs a construction the fillet verb already is.
- `.tangent()` in a step and `tangent` as a relation become two ways to state one fact, chosen by which form a loop is in.

B's form is still right as something *derived*: steps and relations lower to exactly that graph of pieces, incidences and relations, and the planner reads it. What mine loses: removing a tangency rewrites a step, where B just deletes a relation. *(likely)*

**D2. Build or refuse. B moved me most of the way.** Two facts:

- B is right that closed forms keep a flush wall provable, and that I had kept this only for linear equations. B was unsure whether a square root survives the second rung. It does in principle: that rung holds `sqrt` as an atom whose square is known (`geom-core/src/sym/algebra.rs` rule A; ERROR-DESIGN E12). So ordering in closed form buys more than I claimed.
- The mate fold is the precedent, and I had missed how close it is.

So closed-form ordering becomes the first and main way a sketch is read. But I do not accept refusing the rest, for a reason found on my own example. **B's vocabulary cannot say "equal" without saying how much.** It has "equal is reading one variable", and a variable always has a value or a definition. "This gap equals that gap" (my slot, midway in its plate), "these two bends have the same radius, whatever it is", and "symmetric" have an unknown common value. These are among the commonest things people say. Some of these order easily once the unknown is carried along: an S-bend of two equal tangent arcs between two lines is one quadratic in the unknown radius (I checked five cases, each with one positive root). So the planner must carry unknowns, and then the boundary of what it can order is a matter of algebra that no user can see. A refusal there would say nothing about the person's sketch. It would be `Refusal::Unbuilt`, which is honest, but it is a gap and not a design.

**D3. Drawing or sides. I hold the drawing, but it is now the closest question.**

- *For B:* a side is what matters and a coordinate is not (`[intrinsic.contingent]`). It is readable and diffable. A Python author writes `"left"` and no guess. Python today is the main way in.
- *Against B, first:* sides on relations do not cover everything, and B says so. A `turn` over three points fills some gaps, but which `turn`s are needed depends on the plan. Adding a relation can make one missing and leave another contradicting the new shape. The person then answers a question about our planner.
- *Against B, second:* sides do not pick among the solutions of a cluster that has no closed form, which has more than two. If D2 is "build", something else is needed there, and then there are two rules.
- *Against my own round 1:* choosing by "the same signs as drawn" in the plan's steps would make a saved document's meaning depend on our planner's version. Following the straight path does not, since that definition mentions no plan. So the path stays the rule, and a closed-form step is a cheap way to prove it: show that its discriminant stays positive along the path. For a single triangle given by its sides this never refuses between two buildable values, because the triangle inequalities are linear.
- *B's charge of a large jump refusing (`c` from 8 to 3)* is right against W2's box and does not apply to a path.

My answer has a real weakness: a Python author must give rough coordinates, and a careless one picks the wrong solution without a word. The mend is that signed distances and directed angles carry their side in both designs, so few choices are left to the drawing, and evaluation can list those that are.

**D4. Hold or pin. I hold `hold`.** *Pin as drawn* writes 23.41 mm as a dimension, which is the confusion of meant and drawn numbers this work should end. It also makes the next relation over-constrain the sketch, where the editor could have released a hold by itself. B's report does not argue the point.

## Both answers on the examples

| Sketch | Mine | B's |
|---|---|---|
| B's slot (centre `d`, `h`; length `L`) | builds, all linear, provable | builds, provable |
| My slot (rim to rim, midway) | builds, all linear | "midway" cannot be stated. The person writes the formula `(H − W)/2` |
| Triangle, `c` 8 → 12 → 8 | refuses, then above | refuses, then above |
| The same in Python | needs a rough point | needs `turn`, and reads better |
| S-bend, equal unknown radii | one quadratic | cannot be stated |
| Existing stepped profile gains one relation | a relation is added | the loop is converted to the other form |
| **Hardest:** a hexagon given by its six sides and three long diagonals (rigid, contains no triangle to start from, several solutions) | solved as one block, path from the drawing | refuses; no list of sides would settle it if it did not |

## 3. A third state

**Yes, and I now recommend it: my stored form, read by B's planner, with one block kind for what closed forms cannot order.** It is coherent because each part has one job:

- **Stored:** steps, sketched numbers, relations, the drawing.
- **Read:** lowered to one graph of pieces, incidences and relations, which is cut into blocks from the graph alone. A block's kind (direct, a quadratic, or coupled) is decided by the graph, so there is no "try one, then the other" (`[one-way.readings]`: one match, one method per arm).
- **Chosen:** by one rule for every block, the path from the drawing, which mentions no plan.
- **Failure:** one vocabulary, naming relations.

It is no average. It drops my "linear only" elimination and general Newton as the main reading, and it drops B's second outline form and written sides. The coupled block can be built second and refuse as `Unbuilt` until then: same stored form, same rule, no document changes.

## 4. What would change my mind

| Number | Value | Change |
|---|---|---|
| Fully fixed real sketches ordered by closed forms, **with unknown common values carried** | ≥ 98% | Coupled blocks are not planned. The case for storing coordinates weakens, and I would take written sides if the third row also holds |
| | 85–98% | The third state as written, coupled blocks second |
| | < 85% | Coupled blocks go in the first build |
| Paths that refuse although start and end both build and a person sees one answer | > 2% of ordinary edits | My rule fails. For ordered blocks I would go to B's sides |
| Two-root steps settled by a side on a relation the person already stated, with no extra `turn` | ≥ 95% | B's D3 becomes better than mine |
| Pieces of path per ordinary edit | median > 10, or a tenth of a second per rebuild | Prove at commit only |
| Relations that equate two unknowns (equal, midpoint, symmetric) | < 5% of sketches use one | My D2 objection to B is weak |

If the published sketches are mostly not fully fixed, their share should be counted on the fixed part of each, and said so, since the remainder tests nothing.

## 5. Recommendation as it stands

1. **A sketch is the profile's own steps, in which a number may be sketched, with relations that fix it.** No second outline form. *(likely)*
2. **It is read by a float-free planner into closed-form blocks**, exact at every scalar and provable downstream. What no closed form orders is one coupled block, solved by our own Newton with an interval proof, built second. *(likely; the split depends on the measured share)*
3. **The solution kept is the one reached in a straight line from the drawing**, for every kind of block. No jump, no write-back. *(likely in principle, unsure against sides until row 2 of the table is in)*
4. **Unfixed numbers refuse, and the editor writes them as held where drawn**, not as dimensions. Extra relations refuse as a set. *(likely)*
5. **For Ev:** 1, 3 and 4, and that W1–W8 is replaced for sketches. Item 2 follows from existing clauses, except that it closes `[open.sketch-solver]` without adopting ezpz.
