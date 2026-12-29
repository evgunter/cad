
**Verdict: APPROVE-WITH-FIXES.** I found no false certificate. The fixes are to the rows: two clauses of the new arm are pinned by nothing, and the bowed half of the liveness row cannot go red for its stated reason.

## What was run

- **The lemma, derived independently.** It holds. Both integration paths stay in the rectangle, and `γ′` is fixed at the outer point, so the interval `m·Φ_xy − (t·Φ_xy)·slope` encloses the integrand. A rational wall keeps `Φ_x = 0` on the collapsed row, and `rect_jet` hulls every knot cell by the quotient rule.
- **Oracle** (`crates/topo/src/injective/presentation_rows/r12116-oracle.rs`), through `departure` in both orders, with truth by formula in local coordinates.
  - **At 1e-9:** 6,494 cell pairs; all 4,704 that meet were refused, at depths from under 1 ε to 1e5 ε. No order mismatch.
  - **At 1e-6 and 1.37e-12:** the rotated subset, 614 and 874 pairs, same result.
  - **Covered:** straight, planar-bowed and twisted struts; the wall reversed, transposed and rotated; two pointed walls; weights that vary on both axes.
- **Mutants**, by env switch: the PR's six rows against all ten; the oracle's `[plain]` subset against the first three, and its short-span fixtures against the last two.
- **`sweep`:** the PR's two tests pass at all three ε and go red with the reading off. Four valid lofts of mine embed. A neighbour folded through the pointed wall is refused by the door at 20 ε and deeper; at 3 ε it builds and is refused on the pair budget.

| mutant | PR rows red | oracle |
|---|---|---|
| reading off (as main) | 4 | straight and twisted controls die |
| sign at the cell's middle | 2 | 251 bad |
| `Φ_xy` at the strut alone | 1 | 113 bad |
| slope at the point alone | 1 | 0 |
| `own_boundary` always true | 2 | not run |
| axis swapped; end swapped | 5 each | not run |
| `params.is_some()` dropped | 1 | not run |
| **`under_graph(piece)` dropped** | **0** | short-span fixtures flip to parted |
| **`on.holds(regular)` dropped** | **0** | short-span fixtures unchanged |

## Findings

**MINOR 1. The parameters' range is pinned by no row** (`crates/topo/src/injective.rs:28019`; sure, run). All six rows pass with it dropped. My fixture has the strut's edge span end at 0.9, 0.875, 0.995 or 1 − 1e-12 while its image covers the side. On a straight or twisted strut the head refuses all twelve; the mutant parts ten.

**MINOR 2. `on.holds(regular, false)` is pinned by nothing** (`:28017`; sure for the rows, run; unsure it is reachable). No row and no fixture of mine changes with it dropped. It probably needs a pair with two shared edges.

**MINOR 3. The bowed half of the liveness row cannot go red for "read under a plane alone"** (`pointed_wall_rows.rs:160-181`; sure, run). `strut(0.3)` lies in one plane, so `spline_plane` offers main's banded plane. With the new reading off, 180 of 192 of my bow-0.3 controls are still parted, against 0 of 192 straight and 0 of 192 twisted. So no row shows the graph corner parting anything on a curved strut. A twisted strut does: all my polynomial controls on one are parted at the head, at every size and orientation.

**NOTE 4. `a_corner_at_a_point_is_read_only_where_its_side_is_the_struts_own` holds at bow 0 only** (`pointed_wall_rows.rs:286-317`; sure, run). At bow 0.3 the same walls (0.6 ε off, a rounding off, a short span) are parted at all three ε, and still with the reading off. That is main's plane reading with its ε, not a regression. "A side that stands off the strut by a rounding is not read" is true of the arm, not of the pair.

**NOTE 5. The PR body contradicts itself** (sure, run). It says each "red when" was run, and "(not run)" for the axis and end swaps. Both go red in five rows.

**NOTE 6. Rational walls** (sure, run). No false certificate. They are read at cells of 1e-2 and smaller. At 0.25 the rate enclosure is [−7.6, 1.96] where the polynomial wall gives ±0.986, so the cell is cut.

**NOTE 7. A graph that runs on** (`:28019`, `on.run`; unsure, inspection). Where the other face's curve runs on along its next edge at V, `γ` steps at the junction by the two carriers' gap. A wall leaning over the strut's end crosses that step, and "concedes nothing" then leaves the gap out. I built no fixture.

**NOTE 8. Concessions** (likely, inspection). `one_spread` reads the corner's regular side by value on a straight graph and concedes it on a curved one. The side is exact, so the pair's total is the other face's one ε, as claimed.

**NOTE 9. Dispatch corrections** (sure).
- `certify_pair` is a test wrapper over `departure`; the rows and my oracle call `departure`.
- The piece is the hull of what either box reaches, so the comment at `:33151` is true.
- `collapsed_sides` is untouched by the diff. It compares by bit identity, so a short side or a signed zero is a regular side.
- No other reader of `Along::params` sees a corner: `lists_both` wants two edges, and `ending`/`under_graph` reach a corner only from the new arm.

## Ratings

- **Idiom and structure: 4.** The arm is small and the linear branch is unchanged; "own boundary" travels as `params.is_some()`.
- **Test quality: 3.** Eight of ten mutants die, but two clauses are unpinned and the bowed liveness is vacuous.
- **Honesty of docs and comments: 4.** The arm's claims held under test; the body overstates "each was run" and the reach of "not read".

## Style

The three that matter most are S1, S2 and S4.

- **S1 (Q4, sure).** `injective.rs:6620-6627` says parameters are "read for a whole side or curve only", then gives a non-whole side that has them. `under_graph`'s doc (`:6887-6897`) and `sign_on`'s "one rule" (`:27914`) do not know the corner, which adds `params.is_some()` at the call site (`:28018`). The class is one rule with a second spelling at its caller.
- **S2 (Q7, likely).** `regular.params.is_some()` means "the side is the edge's own stored curve". That is a boolean carried as an `Option` of numbers equal to the cell's own range, and it cannot be read at `:28018` without `:11683`.
- **S3 (Q5, likely).** The module docs (`:441-448`) still describe a collapsed side as read under a plane through the stored vertex.
- **S4 (Q1, likely).** `pointed_wall_rows.rs:17-150` re-spells `spline_seam_rows.rs:17-200` at another degree: the wall formula, `strut`, `carrier`, `face_on`, `parted_on`. Each new spline-wall row file probably brings its own; `spline_quadrant_rows` and `wall_corner_alone_rows` are where I would look next.
- **S5 (Q1, likely).** `:11683` is a third hand-written `Params { t, periodic, lap_width: None }`. `own_boundary` and `one_spline` each spell `same_content_by(.., |a, b| one_value(a, b, false))`.
- **S6 (Q7, unsure).** `own_boundary`'s parameter `at` shadows the function, hence `self::at(at)` (`:6960`). It builds an `Arc` copy of a row at each corner only to compare it. `mark` runs for the collapsed side too.
- **S7 (Q2/Q8, unsure).** `sign_on`'s doc gains 29 lines for 12 of code. "The bound is the same" is said of a sign argument, with no sine bound formed.
- **S8 (Q6, likely).** Two disclosed gaps cite no tracker row: the leaning loft refused at `Interval`, and no body reaching a curved strut to a point. The body's counts (331 tests, 703,579 splits, 52 / 1,050 / 2,247 corners) have no register and predate the last merge.
- **S9 (sure, cosmetic).** `.config/nextest.toml:3592-3596` puts the new timings under the torus-and-spiric heading; `:5434-5435` sits inside another file's list.
- **S10 (unsure).** The row about two planes at a shared vertex now carries a body whose pair is two spline walls.

Questions exercised: Q1 to Q8.

## Not checked

- **The merge base was not built.** The reading-off switch stood in for main; the linear branch is unchanged in the diff.
- The `Interval` lane.
- An analytic neighbour (plane, cylinder, cone) at V.
- Scaled weights, inserted knots and a reversed side, by fixture. By inspection the exact compare refuses each.
- Whole suites, clippy, fmt, the doc gates, and the 331-test walk claim.
- The oracle at 1e-6 and 1.37e-12 beyond the rotated and fixture subsets.
- Near-degenerate valid lofts (the neighbour 1e-3, 1e-6 and 0 clear of the pointed wall) are refused on the pair budget for the two walls that share the point alone, 127 to 150 s each. I did not compare them with the base.

