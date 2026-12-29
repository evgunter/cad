

**Verdict: APPROVE-WITH-FIXES.** I found no false certificate. The fixes are two untested guards and some prose.

I read the PR's rows before I wrote my oracle, so its walls are my own but it is not blind.

## What I ran

**Oracle, through `certify_pair`:**
- **Walls:** random pointed walls of degree 1 to 3, some with interior knots, about two thirds rational with weights that vary both ways. Struts are straight, or bowed off the axes. The neighbour is plain or pointed. Charts are swapped and flipped, and cells run from 0.5 to 1e-3.
- **Crossings:** one curl parameter per wall is bisected until the wall crosses at 1.1, 1.5, 2, 3 or 5 ε by formula. Folds and near-0° angles are included, and each pair is asked in both orders.

| Walls | Asked | Certified with the PR | Certified with the reading off |
|---|---|---|---|
| Crossing past ε (six seeds, two per ε: 1e-9, 1e-6, 1.37e-12) | 1,140 | **0** | 0 |
| Clean, same seeds | 1,638 | 631 | 41 |
| Crossing, two more seeds with the mutants on | 163 | **0** | 0 |

- **It can fail.** In those last two seeds, signing at the cell's middle certified 25 crossing walls, and signing at the strut alone 50.
- **Order:** the two orders never disagreed.
- **Hard turns:** 65 crossing cases on struts turning hard in the cell gave 0 certified; 543 of 835 clean ones were.
- **Incomplete:** one further seed (1e-9, N=700) hit my time limit and gave no result.

**Lofts, through the public door (1e-9 and 1e-6):** I turned a square's foot under a triangle.
- At 0°, 40°, 80° and 100° all four are embedded. With the reading off, all four are refused at 1e-9.
- At 120° to 180° the two outer walls cross beside the point by formula. The loft door refuses to build those, so the embedding question never sees them.

**The PR's tests:** its six rows and two sweep tests pass at all three ε.

## Claims

1. **Lemma: holds.** At a fixed point `γ′` is one number and only `Φ_xy` varies along the path. The rate encloses every slope against every `Φ_xy`, and the path stays in the rectangle. Weights don't matter: a side whose control points are all V is V whatever they are.
2. **One `ψ`: holds.** Both faces share one graph and piece, and a corner whose range the piece does not hold is refused.
3. **`own_boundary`: I could not fool it.**
   - Refused on a straight strut: weights doubled on the wall alone, a knot inserted, the strut stored in reverse, a last row 1e-300 long.
   - Accepted, rightly: weights doubled on both, a signed zero, the edge as an upper piece of the side.
   - A fitted wall is refused by its match arm (inspection). I found no other non-test reader of `params` that sees a corner's.
4. **Concession: this face's is zero, with one caveat (NOTE 4).** The other face's is its one distance. Moving the vertex 0.9 ε changed no answer.
5. **Collapsed side: correction.** `collapsed_sides` alone doesn't give "one point exactly" (MINOR 2). With points at both ends of the strut, the cell at the top is read, and one holding both is refused.
6. **The dropped vertex condition: harmless.** The corner's reading depends on the chart alone. A strut cut at 0.9 with the cell over the cut, and one ending short of the point, are both refused, crossing or not.

## Findings

**MINOR 1. Two of the guards have no row.** `crates/topo/src/injective.rs:28017`, `:28019`. Sure, demonstrated. With `on.holds(regular, false)` dropped, or the `under_graph` range check dropped, all six rows still pass, and so did my oracle. I found no pair that reaches either one, so this is a test gap and not a hole. Either add direct `sign_on` rows (another edge's key; parameters past the piece) or say at the code that they are defensive.

**MINOR 2. The exactness argument cites the wrong function.** `injective.rs:27866`, and the PR body. Sure, inspection. The text says `collapsed_sides` decides on stored values, "so `Φ_x` is zero on it exactly". That function compares by bit identity, and its helper's docs say that at an enclosure this doesn't show one point. What makes it exact is `spline_ends`' `one_real` check (`:10152`), and `own_boundary`'s `one_value` at the shared control point. Someone relaxing `spline_ends` would not learn from this text that the lemma rests on it.

**MINOR 3. Two doc sentences went stale.** Sure, inspection.
- `:27916`: under the graph "every side and curve is read by one rule", where a side off its edge's own line or circle is zero if it lies on its edge. A corner's side now also needs `own_boundary`.
- `:6892` (`Along::under_graph`): such a zero "has none read". It now can.

**NOTE 4. "Concedes no strip at all" may be too strong where the graph runs on along a next edge.** `:27874`. Unsure, inspection. `γ` steps at the junction by the two edges' end gap (module docs, "A closed spline's join"), and the mean-value argument doesn't cross a step. If the other face's curve runs on past V, this face concedes that step. Any plain side under the graph does the same on main. I built no such pair.

**NOTE 5. A graph over a spline strut never reads the other face's distance by value.** `:27875`. Likely. My plain neighbour stood 1.1 to 1.9 ε off a straight spline strut and was still certified. The likely reason is that a spline is not a line carrier, so its zero counts as `CurvedGraph` and is conceded. Tier 3 should refuse such a body, and `a-shared-cells-error-with-no-value-read-is-conceded-once-for-each-face` covers the gap. That row says a side on a straight edge "always has a value", which a straight spline strut seems to contradict.

**NOTE 6. The PR's rows are all unweighted.** `pointed_wall_rows.rs:49`. Sure. My oracle covers rational walls, but nothing in the tree does.

## Mutants against the PR's rows

| Mutant | Rows red |
|---|---|
| Corner read under a plane alone | 4 |
| Sign at the cell's middle | 2 (folded, crosses) |
| Sign at the strut alone | 1 (crosses) |
| Slope at the point alone | 1 (leaves along the strut) |
| `own_boundary` always true | 2 |
| Axis swapped (the PR's "not run") | 5, its own row included |
| End swapped (the PR's "not run") | 5, its own row included |
| End-of-domain check dropped | 1 |
| `params.is_some()` dropped | 1 |
| `on.holds(regular)` dropped | **0** |
| Range check dropped | **0** |

Every "red when" in the unit table is true. The sweep tests' own claim I checked only through my lofts.

## Ratings

- **Idiom and structure: 4.** The change is one arm and one small predicate, reusing `under_graph`, `rate` and `same_content_by`.
- **Test quality: 4.** The rows take the truth from a formula, ask both orders and go red as stated. They miss two guards and all weights.
- **Honesty of docs and comments: 4.** The body discloses what it doesn't reach and what it didn't run. Points off for MINOR 2 and 3.

## Style

- **Q2 (matters most), likely.** The new doc block at `:27849` is about 28 lines for some ten lines of arm, inside a `sign_on` comment that already ran to hundreds. Its safety argument is spread over `own_boundary`, `present_chart`, `spline_ends` and this block, and MINOR 2 is what that costs.
- **Q7, likely.** `params` now means two things: "whole side, parameters read" and "corner side, exactly the edge's own curve". The arm tests `params.is_some()` as a proof of exactness. A named field or type would hold what the comment holds now.
- **Q1, unsure.** `own_boundary` picks a row by axis and end by hand, as `ssi/boundary.rs:1309` and `ssi/known_line.rs:88` also do. That is a third copy of the choice.
- **Q2, sure.** The comment at `:28014` ends `("Such a corner under the graph", there)`, and "there" has no referent.
- **Q3:** see MINOR 1; I saw no always-true assertion.
- **Q4:** see MINOR 3.
- **Q6:** the 4 mm loft and the turning middle section both have tracker rows.

I exercised Q1 to Q4, Q6 and Q7, and Q8 only around the touched functions. I did not do Q5.

## Not checked

- The 331-test walk comparison and the split counts.
- Lofts with curved sections, or `Interval` lofts of my own.
- A graph with a run beside a pointed wall (NOTE 4).
- Clippy, the doc gate and the wider suites.

