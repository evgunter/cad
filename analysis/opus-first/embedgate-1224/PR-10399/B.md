Review report, PR 10399

**Verdict: APPROVE-WITH-FIXES.** I found no exactly built crossing pair that certifies, and no pair read worse than before. The body row is red without the cut. What needs fixing is claims that are untrue or too strong, in the docs and the body's table, and a thin guard on the wiring.

Frozen head, ε = 1e-9 unless stated. "Base" below is this tree with the on-edge cut switched off at run time, not a build of main.

## Findings

**MINOR 1. What is conceded is understated.** `injective.rs:18249` ("a corner's error at `V`, and nothing along the edge") and the body ("within ε of the line's end"). Sure, run.
- With both planes exactly on the line, a pair certified by the cut meets 12.3 ε past the line's end. The hinge is 1.336. One face's corner is 3.98 rad and holds the continuation. The other's is 3.073 rad, with its arc starting 0.88 ε off the line's end, outward.
- The bound is ε over the sine at which the arc leaves the line's continuation. The 1/16 lean keeps that to about 16 ε (derived, not run).
- The module docs (`:275`–`:310`) allow ε over the lesser departure sine, so I don't count this as unsound. But `:310` names only `present_cut_corner`, and the new doc and the body say something tighter.
- "The arc may start up to ε from the line's end" is also loose. The moved corner is held within ε of the end, and the arc's start within ε of that corner. The cut read an arc starting 1.20 ε off, so the table's "past ε: not" holds only for the directions the rows try.

**MINOR 2. No topo row guards the cut's use in `departure`.** `cut_corner_rows.rs:1007`, `:1053`. Sure, run.
- With the on-edge cut off, `departure` gave the same outcome on all 6,750 distinct pairs of my grid. It also certified the same 976 of 1,176 clear pairs in 1,500 drawn ones.
- So every `certified(..) == true` assertion in the new rows passes without the PR. Only the helper `cut()`, which calls `cut_apart` directly, goes red.
- The wiring rests on one sweep row, which asks nothing at 1e-12. No unit fixture has the shape that was refused.

**MINOR 3. The body's table of breakages is wrong in places.** Sure, run on topo's 23 cut-corner rows and the body row.

| broken | body says | I get |
|---|---|---|
| only corners past a straight angle cut | the body row | the body row and six topo rows, the parted row included |
| no cut on an edge | four topo rows, body row | also `a_partner_turned_back…` |
| never read at `V` | parted, drawn | also `a_partner_turned_back…` |
| curve's piece left out | three rows | also `a_partner_crossing_the_arcs_piece…` |

The last two lines of the table are right. The errors understate the rows' strength.

**MINOR 4. A row's "Red where…" is false.** `cut_corner_rows.rs:1190`. Sure, run. `arcs_starting_past_the_shared_lines_end…` says it is red where the curve's piece takes its corner unread. With that decision removed it stays green, and only `an_arc_starting_off…` goes red. By my reading, the check that the arc starts within ε of its corner refuses 1.2 ε and 3 ε there first.

**MINOR 5. Docs left behind by the change.** Sure, by inspection.
- `:24453`: `cut_apart` still says corners "of a straight angle or more", but on an edge it cuts at any angle. The paragraph also has an unwrapped line.
- `:24132`: the call-site comment still says "at a vertex shared alone".
- `:18132`: `Uncut` still explains only `present_cut_corner`. `Walls` doesn't say that it also covers a shared edge that is curved or doesn't end at the vertex.
- `:18702`: `present_quadrant`'s caller list omits the new caller.
- `departure`'s numbered list, "the one place they are listed", gives the plane through a vertex only where the pair shares that vertex alone. The cut now also asks it with a shared edge near.
- `work/embedchart/two-faces-that-share-a-vertex-alone-and-touch…md:88` still says the slow list has 20 s, which this PR corrects.

**NOTE 6. Each face's slip is decided alone.** Sure, run. Both arcs' ends 0.99 ε to the wrong side of the line, one per face, are parted by the cut at hinges 0.2, π/2 and 2.5; 1.1 ε is refused. The module docs say "held within ε on its own and not summed". So "one ε for the pair, both slips together" is not what the tree states. `departure` already certified these pairs on the base.

**NOTE 7. An older reading concedes far more on the same shape.** Sure, run. Two straight-on arcs, one starting 0.5 to 0.9 ε outward, certify through `departure` while sharing a stretch out to 8e5 ε (0.8 mm). `cut` refuses all of these, so this PR doesn't cause it. It deserves a tracker row if none covers it.

**NOTE 8. `at_its_corner` (`:5454`) takes any presentation whose ranges start at exactly 0.0.** Likely, by inspection. A curved partner's chart rectangle passes when its corner is at chart (0, 0) and not elsewhere, so what is certified could depend on the chart's origin. It is sound either way. The doc says "no quadrant's" gives `None`.

**NOTE 9. The cut can depend on which face comes first.** Sure, run. One of 1,500 drawn pairs, coplanar within 1.1e-6, gave `[true, false]`. `departure` certified it both ways.

## The claims

1. **The pieces hold the corner: holds.** The segment argument checks out by reading. Of 4,000 drawn cells (arcs up to 0.97 of a turn, a third edge, the vertex passed twice, a short line), the 1,016 cut had every arc point in its piece and no other edge or line end in the cell. All 1,000 with the vertex passed twice were refused.
2. **Zeros: hold**, by inspection. Extra region costs certificates only.
3. **Concession**: findings 1 and 6.
4. **No crossing pair certified: holds for exact fixtures.** My oracle drew 1,500 pairs with hinges from 1e-6 off 0, π and 2π, and bends from 1e-3 to 100 per metre. 324 cross and none certifies.
5. **Who is asked: holds.** Outcomes match the base. Cost per ask is unchanged where the pair was already read, and about 20% more on a crossing pair. `Smaller` ends once the corner is cut (inspection).
6. **Folded faces: hold.** Hinges of 0, 0.5 ε and 3 ε are refused. The two pieces on the line must still part by their levered sines.
7. **Rows**: findings 2 to 4. All 23 pass at 1e-6, 1e-9 and 1e-12. The body row passes at 1e-6 and 1e-9. At 1e-12 it asks nothing and prints so, confined to that refusal below 1e-11, as stated. With the cut off, exactly one pair is refused, `Uncertified`/`Departure`.
8. **Slow list**: 4,908 s matches the tracker's measurement. I did not re-time it.

## Ratings

- **Idiom and structure: 4.** `CutArm` with `onto` and `half` shares the machinery between the two cuts, and the refactor of `present_cut_corner` reads as equivalent.
- **Test quality: 3.** The refusal rows are strong and held to closed forms, but no topo row sees the change through `departure`.
- **Honesty of docs and comments: 3.** The 1e-12 gap and what was not run are disclosed well. The table, one "Red where" and the concession are not accurate.

## Style

- **Matters most** (sure): `reach_split_gate_azimuth.rs:802`, `assert!(not.is_empty(), …)`. The list is named `not`, so a correct assertion reads as its opposite. I took it for an inverted test until I ran it.
- **Matters most** (likely): `cut_corner_rows.rs`, `on_an_edge`. It has its own `asked` and `certified` beside `Pair`'s, and its certificates are not held to `held_to_the_grant`, as the vertex-alone rows' are. No on-edge row lifts a plane off the line. Finding 1 lives in that gap.
- (likely) `present_cut_corner` and `present_cut_on_an_edge` are the same steps with the strip given to the other arm. The difference is told in two long docs, not in one function's parameter.
- (unsure) `at_its_corner` matches on zero shapes and exact zeros to recognise a quadrant. A quadrant could say that it is one.
- (unsure) `join2`'s shape is disclosed as having no row here, with no follow-up named.
- (unsure) `cut_ray` passes the same pair twice to `ray_between`.

Questions exercised: Q1, Q2, Q3, Q4, Q6, Q7. Q5 and Q8 only around the changed code.

## Not checked

- Topo's full fast set, sweep beyond the one body row, editor-core, all slow rows, clippy.
- The at-rest gate merge and `join2`.
- `Interval` families, and curved partners against a cut plane.
- Pairs with lifted planes against a depth oracle: I measured distances only.
- The 5,003 s figure and the new rows' listed times.
- A build of main itself.
