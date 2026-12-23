# Review B of PR 10121 (`lever/corner-side`, head `88a9fb1d6`, base `e600ac2ef8`)

**Verdict: APPROVE-WITH-FIXES.** MAJOR-1 is a false `Together` on legal geometry and should be fixed before merge; the rest can follow. The walk and the wall lane gave no false side in about 8,400 random pairs and 104 placed poses against an oracle of my own.

Probes: branch `lever/corner-side-review-b` (`82e86b8cc`, one commit on the head), file `crates/geom-brep/src/claim/edge/rows/review_b.rs`. Isolation kept: I read no other review, branch or summing-up comment (the PR has no comments).

## Findings

**MAJOR-1. `Together` is given over the longer of two arcs past a half turn.** `claim/edge.rs`, `edge_side` (`shorter` by `far_distance`) and `stated_apart`. DEMONSTRATED, red probe `review_b_two_arcs_of_one_circle_past_a_half_turn_are_not_together_over_the_longer`.
- Two arcs of the unit circle out of one point, 350° and 190° (also 300°/190°, 200°/185°): `Together`, and `part()` is the 350° arc's whole span with `against` the 190° edge. Past 190° the part stands up to 1.35 m (chord of 85°) off the other edge.
- Cause: both arcs' far distance is the diameter, so "shorter" is a rounding tie (or, with the longer arc `1e-10` tighter, decidedly the longer one). `stated_apart` then compares the conics at equal parameter over the part's whole turn, whether or not the other edge runs that far.
- Same answer at `Interval`. 359°/181° happens to pick the right arc.
- The spec's own "lesser of their two far distances" does not order edges that turn past a half turn; the spec needs a word on it too.

**MINOR-2. A part the other edge comes back and cuts across is still read `Clear`.** `edge.rs`, `clear` / `Pair::nothing_nearer`. DEMONSTRATED, red probe `review_b_an_edge_that_comes_back_across_the_part_is_not_one_sided`.
- The other edge runs out the x axis, turns at two creases and comes back up through `x = 0.01`. The part (`y = −1e-4·x²/2`) is read `Clear` Negative with its known point at `x = 0.0195`.
- At `x = 0.01 ∓ 2.5e-9` the part stands 2.5e-9 on each side of the returning branch, which is nearer than the 5e-9 it stands under the axis. So `AllOnSideOrZero` is false by 2.5 to 5 ε, and the edges cross inside the part.
- `nothing_nearer` reads the rest of the other edge at the known point only. Contrived for a valid body; a pinch reader on an unvalidated one could meet it.

**MINOR-3. The rows do not hold the walk's bound.** `edge.rs`, `Pair::range`; `carrier_distance.rs`, `signed_range`. DEMONSTRATED by mutants of mine (table under claim 12).
- Five terms of `range` can each be deleted with every row green, and with 480 pairs of the PR's search plus 800 of mine green at effort 20: the other edge's bend in `curl`, `astray`, the `κ·deep ≤ ½` gate, the foot-error term on the slope, and the `slack` gate.
- Dropping `curl`'s other-edge bend, or the whole curvature term of `signed_range`, turns only `a_spent_budget_refuses` red, a row that pins a refusal. No row shows a false side from either.
- I could not build a false answer from the `curl` mutant by hand: for a parabola-like distance the tangent line errs on the safe side. So the terms are untested, not shown wrong.

**MINOR-4. No row exercised the wall lane's cut or its side flip.** `edge.rs`, `first_out` call and `above_is_left` in `against_wall`. DEMONSTRATED: replacing `first_out(..)` with `SHARES`, or dropping the flip, leaves all 50 rows green. My `review_b_a_rim_and_a_cut_read_their_side_however_they_are_stored` turns both red (32 and 24 of 48 cases). The head itself is right on all 48.

**MINOR-5. `Apart`'s doc says "their directions order them"; near a straight angle they do not.** `edge.rs`, `EdgeSide::Apart` and `apart`. DEMONSTRATED (green probe `review_b_apart_at_a_straight_angle_does_not_order_the_directions`): a line leaving along `−x` tilted `±1e-12` against an arc leaving along `+x` is `Apart` both ways, and the order of the two directions flips with the tilt. `Apart` carries no sign and no claim, so a caller that wants convex or reflex at a smooth vertex is back at a tangent's sine times a lever, which is the work item's defect. PR 2 must say what it reads there.

**MINOR-6. Two splines of one geometry and different nets refuse past about 0.1 m.** `edge.rs`, `walk`. DEMONSTRATED by timing probe: a parabola and its exactly degree-raised cubic over 0.9 m are `Unread(Unsettled)` at ε 1e-9 and 1e-12 (the PR's row uses 0.004 m). The body's third class discloses the budget, not that identical geometry refuses, nor that at 1e-12 the reach is about 4 mm. An overlap reader on imported splines will meet it. No tracker row schedules it.

**NOTE-7. Squareness of the wall is shown at the point only.** `against_wall` tests `up·left ≥ ½` at the start; the door takes `n`, not the face, so it cannot show the wall cuts the face squarely along the part (spec: "only where it is shown to"). Right for planes, cylinders and cones; a ruling of a twisted face is unshown. BY-INSPECTION.

**NOTE-8. `DepartureRefusal::InBand(None)` also carries "the budget proved nothing"**, which is unread, not in band (`most_the_other_way`, `Err(_) => InBand(None)`). `edge_side` maps it to `Unread`; `topo`'s two callers map it to "no departure". BY-INSPECTION.

**NOTE-9. No hosted run exists on this head.** The PR is a draft: `gate ok` is success with every job skipped. The verdict rests on the body's local run alone.

**NOTE-10. Cost.** Release build, one call that spends the budget: 0.26 to 0.39 s at `f64`, 0.8 to 1.2 s at `Interval`. A `Together` over 0.9 m at ε 1e-9: 70 ms and 250 ms. Per pair of edges at a corner.

## The claims

1. **Sides: held but for MINOR-2.** 7,200 random pairs at effort 60 over three seeds plus 1,200 at effort 30 (lines, arcs, ellipses, parabolas, cubics; anywhere in space, any plane, stored either way, arcs up to 6 rad, half of them near copies; ε 1e-6, 1e-9, 1e-12) against the true nearest point of the whole other edge. Two flags, both my oracle's rounding at coordinates over 1,000 m (floor exceeded by 2e-13 and 4e-13). 56 poses against a whole circle: all `Clear` and right.
2. **`Together`: broken**, MAJOR-1. Otherwise held on about 540 random `Together` answers. `stated_apart`'s station bound is right by my derivation (`|f′| ≤ |rates| + |bends|`, half a station).
3. **`Apart`: held by derivation** (45.7° between the runs, `0.71·s > s/2`, 0.2·s of room for ends ε apart). No random pair reached it (tilts under 0.5 rad); the PR's row and my straight-angle probe did. See MINOR-5 for what it means.
4. **`range`: held by derivation** (`d″ = κ₁cos ψ − κ₂cos²ψ/(1 − κ₂d)`, so at most `κ₁ + 2κ₂` under the gate; `astray` has a factor two of room) and by the sampling above. Untested term by term, MINOR-3.
5. **`nothing_nearer`: held at the known point** (the PR's row; the whole-circle poses). It does not cover the part: MINOR-2.
6. **Wall lane: held**, 48 cases (cut's top and bottom, rim stored both ways, normal out and in, rim 20 times shorter and longer, both orders), each `Clear`, right, and ending within the shorter's reach.
7. **`departure`: held by inspection, not run.** Only the end's window is ever skipped; a later window stops the stretch. Moved callers: `topo/src/boolean/sectors.rs:1873` and `:3768`. A new `InBand(Some)` escalates there as a coincidence; any other refusal becomes "no departure". I did not hunt for a rightly answered departure that now refuses; a near-osculating tangency could spend the bisection's budget.
8. **`all_points_on_side_as`: held by inspection.** Fields are private, the compile-fail doc is there, the refusal names are right. Not probed.
9. **Refusals: held**, with NOTE-8. The random pairs refused unread 51 times in 8,400. Cost: NOTE-10.
10. **`f64` bounds: held by inspection.** No new constant at `f64`; `at_least` is an exact order. `Interval` gave the `f64` answer or a refusal on six placed pairs.
11. **Rename: held.** `f625e74d5` maps old lines onto new one for one, test names included. The libm-scopes gate and the foot-seed register row pass.
12. **Rows go red: partly broken.** Of twelve mutants of mine, seven survive every row:

| Mutant | Rows | Random searches at effort 20 |
|---|---|---|
| other edge's bend out of `curl` | red: `a_spent_budget_refuses` only | green |
| no curvature term in `signed_range` | red: the same row only | red (the PR's, case 356) |
| `astray` dropped | green | green |
| `κ·deep ≤ ½` gate dropped | green | green |
| foot error off the slope | green | green |
| `slack` gate dropped | green | green |
| `stated_apart` without its between-stations term | green | not run |
| no cut at the other's reach | green | red on my rim probe |
| wall side never flipped | green | red on my rim probe |
| `Apart` from 41° | green | not run |
| walk along the longer edge | red, 4 rows | |
| known point found at the zero | red, 8 rows | |

13. **Runs:** NOTE-9. The local counts cannot be checked from here. The slow sets were not run on this head, as the body says.

## Deviations from the specification

- The body reports none. Unreported: `Together`'s part by far distance (MAJOR-1); `Apart` with no direction, where the spec says "that they stand clear, and in which direction" (MINOR-5); squareness at the point only (NOTE-7).
- Between two straight edges the spec's known point is the shorter's far end; the walk returns the first piece end past the band. Harmless, since parts nest. BY-INSPECTION.

## Using it

- The door was easy to drive: two `EdgeRun`s, a normal, a band. `EdgeRun`'s fields are public and unchecked (span order, the point being common).
- `Clear` does not say which edge was read. A caller, like my oracle, must find out from the known point. `Together` has the same gap.
- `Apart` holds nothing: no part, no known point, no band.
- A caller cannot tell "spent the budget" from "a crease" in `Unread::Unsettled`.

## Rubric

- **Idiom and structure: 4.** One clear door, claims as types; `edge_side` itself is 115 lines of index juggling.
- **Test quality: 3.** Good poses and a real search, but the bound's terms and the wall's cut and flip are unheld (MINOR-3, MINOR-4), and the search's power at effort 1 is low.
- **Doc and comment honesty: 4.** Docs say what the code does; `Together`'s and `Apart`'s overstate.

## Style

Questions exercised: Q1, Q2, Q3, Q5, Q6, Q7. Not exercised: Q4 beyond `departure`'s callers, Q8 beyond the touched files.

- **(matters most) Q3, `edge/rows.rs`, `a_spent_budget_refuses`.** It is the only row holding the curvature bound, and it pins a refusal of a pair whose true answer is a side. It goes red when the reading gets better. sure.
- **(matters most) Q1, `edge.rs:405` `far_distance` beside `extent.rs:1873` `edge_reach_bounds`.** Two reads of "how far an edge gets from a point", one sampled from below at 64 stations, one bounded both ways. The new one decides which edge is walked. likely.
- **Q1, `edge.rs:391` `flipped`.** `NonzeroSign::flip` exists (`geom-core/src/predicate.rs:276`). sure.
- **Q1, `carrier_distance.rs:852` `signed_range` beside `:154`.** The same swing formula twice; the doc says "`piece_range` bounds its magnitude; this keeps the side". likely.
- **Q1, `claim.rs` `all_points_on_side_as` and `carrier_distance.rs` `off_the_other_way`.** Both spell `Positive => lo, Negative => −hi`. Probably one of several. likely.
- **Q1, `edge.rs` `far_distance` and `first_out`.** Two station loops over the same 64 shares, each with its own bisection. unsure.
- **Q2, `edge.rs` `Pair::range` doc.** Fourteen lines of derivation that no row holds (MINOR-3). sure.
- **Q2, `edge.rs:433` `first_out` doc, "(as its stations read it)".** A sampled cut stated as a fact; an edge that leaves and re-enters between stations is cut late. unsure.
- **Q3, `edge/rows.rs`, `a_side_read_is_the_side_the_edges_stand_on`.** Its oracle tracks the foot by Newton from the last one, as the code does, and every fixture sits at the origin in `z = 0` from `Start`. It panics on any `Unread`, which wider families reach. likely.
- **Q3, same row.** `Apart` is accepted with no check. sure.
- **Q5, `edge.rs` module doc, "Its crossings with the wall are found, so no point is stepped over".** True of crossings; the fix in this PR exists because a touch window was stepped over. unsure.
- **Q6, body's table of unread classes.** Disclosed and unscheduled: no `work/` row for the budget's reach or the no-common-plane class. sure.
- **Q6, "about a tenth of a metre out at ε = 1e-9".** A measurement with nothing that takes it again; my timing probe shows it is about 4 mm at 1e-12. likely.
- **Q7, `edge.rs` `edge_side`.** `read`, `shorter`, `against`, `1 − read` and `walls` as indices and arrays; I would name the two roles once. sure.
- **Q7, `Walked::Spent(Option<V>)` and `unsettled`.** A refusal's reading travels as an optional number and is decided later under the name `edge_side_one_sided`, which `clear` also uses for a different number. likely.
- **Q7, `HALVINGS = 32`, `STATIONS = 64`, `SHARES = 1 << 40`.** Three knobs with no stated reason for their values. unsure.

## Which probes I would keep

- Keep: `review_b_a_rim_and_a_cut_read_their_side_however_they_are_stored` (slow set, 6 to 11 s in debug), `review_b_an_answer_is_the_edges_own_stand_off_anywhere_in_space`, `review_b_an_edge_against_a_whole_circle_reads_its_side`, `review_b_the_interval_lane_answers_as_f64_or_refuses`.
- Keep once fixed (red today): the two named under MAJOR-1 and MINOR-2.
- Keep or drop with the doc: the straight-angle one. Drop: `review_b_what_the_budget_costs` (ignored, a measurement).
