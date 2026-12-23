PR 9827, frozen head d95f16bf8d. Probes: branch `[probe branch]`, commit [probe commit] (it patches injective.rs with env-switched mutants, so it is not for merging).

## Verdict: APPROVE-WITH-FIXES

No MAJOR. I found no wrong presentation and no wrong certificate. The fixes are test gaps and stale or over-stated sentences.
**No gate has run on this head.** GitHub lists one workflow run and one check for it, "merge ref". This verdict is conditional on a green gate that does not exist yet.

New on this head, not measured by the author:
- **Both whole solids are `Embedded` on this head**, without the one-shared scope lifted: ball ∪ donut 5,538 splits, 651 s; donut ∪ ball 5,530 splits, 600 s.
- **A cheaper real body also reaches claim 7**: ball ∪ a rod revolved about `y` (radius 0.2, turned 0.7 about `z`, moved 0.1 in `x`). Its wall is one face with one seam. The sphere/cylinder pair shares two section splines. It refuses at once under main's scope. On this head the pair is `Embedded` (145 splits, 31 s), and so is the whole solid (416 splits, 74 s).

## Findings

**MINOR 1: the later pieces' advance in `curve_onward` is pinned by no row (test gap).** Its doc says that on an edge with no closed form this is "what keeps the run from turning back inside the columns". Those edges are what this unit admits on a sphere and a torus. With only the first piece's advance asked, all 777 `injective::` rows stay green, while my fuzz finds 12 wrong presentations in two seeds, on the sphere and the torus among them.

**MINOR 2: "off the poles, as grown" is not pinned (test gap).** Asking `chart_regular` of `R` before it grows to the other edge leaves all 777 rows green. In `a_spheres_run_is_not_read_on_a_rectangle_reaching_a_pole` the cell itself reaches the pole, so growth is never tested. My fuzz (one seed, 260 cases) did not turn red on it either, so I have no misread to show.

**MINOR 3: `apart`'s copies on a torus's `v` are pinned only by `apart`'s own unit row (test gap).** Dropping one copy on one axis at the two call sites (either sign, `u` or `v`) leaves all 777 rows green. On `v` it matters: `review_a_strand_whose_copy_a_turn_on_is_in_r` is green on the head, and red with either `v` copy dropped, where `R` then holds a second strand of the read edge. Dropping a `u` copy turned nothing of mine red.

**MINOR 4: the mutant table's row for "the other edge's other runs apart" is not this unit's reading (test gap).** `a_wedge_whose_other_arc_comes_back_into_r_is_read_by_no_run` is the one-shared torus wedge. It was the only row that went red in the targeted set (102 rows), so I know of no both-shared row that pins it. In the sphere row, by its own doc, the far end in reach refuses that side as well. The guard is needed: without it my fuzz has 23 wrong presentations in one seed.

**MINOR 5: "No row crosses near the junction, since none can be built" is false for a cell of finite size (claim, and test gap).** The sentence holds only in the limit. Where the two surfaces are nearly tangent at the vertex, the section's other branch passes close by. Fixture: the unit sphere and a rod of radius 0.5, branches at z = ±0.05, both section halves shared. Both faces are presented by the run in cells that also hold the crossing at the other branch, and the pair is refused, correctly. That is one crossing pair, not a sweep. It would make a good negative row (`review_a_sphere_and_a_rod_sharing_two_section_splines`).

**MINOR 6: `ruled_run` is still named as live code (doc only).** `crates/sweep/tests/self_intersection_proves_injectivity.rs:11025, 12028, 12243`. Open tracker rows cite it too, for example `embedchart/a-cylinders-shared-arc-running-on-along-an-unshared-arc-...md:17`. The rename was swept in injective.rs only.

**MINOR 7: the unit's row and the PR body disagree on the whole solids (claim only).** The row's "What moved" table says "whole … now `Embedded`" and takes it back in the next paragraph; the PR body lists pairs. The table is now true: cite the measurements above and drop the caveat in both.

**NOTE 1.** `shared_run`'s doc says an edge through a pole "reaches no decided range and is refused here". An arc that ENDS at the pole, minted with its end stated, does reach under a turn. It is refused earlier, by `corner_lean`, because its row has no rate at the vertex. No misread.
**NOTE 2.** The ball ∪ rod entry gives no recipe that rebuilds it. With an extruded rod (two wall faces) the pair gets past the junction and still refuses after 17 to 31 splits, on all 4 pairs I tried over two placements. "ball ∪ rod" holds for the revolved rod only; say so.
**NOTE 3.** `reaches_under_a_turn` refused 2 of 600 random sphere circles that are under a turn; the wider miss was 0.28 rad short of a turn. Completeness only.

## Claims

1. **Held.** `R` is under a turn and holds the cell, and each run reaches under a turn, so a copy two turns from the nearest lies past `R`. Both torus axes are covered: `runs` lists every lift on the column axis and `apart` reads three copies on the other. A wrong lift chosen in `curve_onward` leaves the true one among `others`, which refuses. Fuzz clean, with random lifts of both edges and the cell.
2. **Held.** 55 presentations with columns over 5 rad, and edges that close on each other, all clean. The fuzz turns red without `clear`'s turn check and without either `apart`.
3. **Held.** Projected rows carry an unwrapped quarter-turn count per piece, so consecutive boxes do not jump branch (read). An uncertified box reads as the whole line and refuses (read). 600 circles and every fuzz edge against dense sampling: none read as under a turn that is not.
4. **Held.** A strict advance on both edges rules out a cusp in the columns. Cusps were about 12% of fuzz cases, none misread. With the advance check removed the fuzz has 375 failures.
5. **Held.** My oracle is my own spline evaluation plus a crossing count over all copies; it shares no code with the reading. Four charts, both loop directions, no wrong side in 8 seeds (about 1,600 presentations in the four I tallied). On the sphere/rod fixture 1,512 side checks off the implicits, also with the pole 0.02 and 0.004 rad from the vertex. Not done: a separate hole-loop fixture, and 16v1 itself.
6. **Held**, but see MINOR 2 and NOTE 1. It is asked on every both-shared run. A sphere's curved rows have no form past the vertex, so they are never read alone there. A cone's focal arc can be, as on main.
7. **Held.** Real body above. Beyond the turn, what `ruled_run` refused and is now read: non-conic carriers, and on a torus any pair not both walls.
8. **Held on fixtures.** Arcs are still read to 1e-14 rad short of a turn on a cylinder, a cone and a torus. With spans widened by 1e-12, 1e-9 and 1e-6 (cylinder and cone, standing in for `Interval`) the loss is about ten times the widening. The three sweep rows of MINOR 6 were not run.
9. **Held.** Both pairs are `Embedded` (612 splits in 183 s; 856 in 285 s). With only the sphere, or only the torus, denied the run, both pairs refuse at 0 splits. I asked the pairs through my own probe, not the committed row.
10. **Held for the author's ten**: each is red, on the row the table names. See the table below for mine.
11. **Falsified as worded**: MINOR 5. Not tried: a third face, or a second shared run coming back into `R`.
12. **Mostly held.** The corrections are above. The four filed rows say what was measured, as far as I can check by reading. `embedchart/a-spheres-corner-of-two-shared-circle-arcs-...` is still open under a title ("is read by no run") that its new section contradicts.

**Mutants** (targeted = 102 corner rows; full = all 777 `injective::` rows):

| mutant | rows red |
|---|---|
| read edge's reach not asked | `a_spheres_two_shared_arcs_that_are_no_run_are_not_read` |
| other edge's reach not asked | the same, and the cylinder's, cone's and torus's turn rows |
| decided lean admitted | the same sphere row, `a_corner_of_two_shared_arcs_is_read_at_a_straight_angle_alone`, `a_toruss_corner_of_two_shared_wall_images_is_read_as_one_run`, `two_shared_arcs_of_two_circles_are_not_read_as_one` |
| cusp advance | the cylinder's cusp row, `a_wedge_whose_other_arc_leaves_against_the_run_refuses_typed`, the same sphere row |
| `clear`'s turn check | `a_run_a_turn_long_in_the_cell_is_not_read` |
| read edge's `apart` | `a_spheres_run_past_a_turn_together_is_read_only_off_its_other_runs` |
| other edge's `apart` | the wedge row only (MINOR 4) |
| pole check | the pole row |
| side flipped | 11 rows, `a_spheres_run_presents_the_faces_part_of_the_cell` among them |
| other edge's lift dropped | 5 rows |
| other edge's lift off by a turn | 11 rows |
| reach over the middle half | 4 rows (the turn rows) |
| reach on `u` only | `a_toruss_two_shared_walls_over_a_turn_read_no_run` |
| one `apart` copy fewer on one axis | none, full (`u` and `v` dropped together, per sign) |
| pole check before `R` grows | none, full |
| later pieces' advance | none, full |
| far-end refusal only | none, full; fuzz also clean, so the re-clear does stand for it, as documented |

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 in part: `sphere_run_rows.rs` read end to end; `injective.rs` (over 72,000 lines) read only around the change.

- **Q1, likely.** Three notions of "under a turn" sit side by side: `under_a_turn` (parameter span), `walls_run` (that, plus kind), `reaches_under_a_turn` (chart reach). `shared_run`'s own argument, that the kind stands in for the reach, applies to `walls_run` and `alone_run` too. `injective.rs:12983, 13024, 13032, 13062`.
- **Q2/Q7, likely.** `graph_read`'s `runs_on` admits every `OnShared::Both` corner on the strength of a comment ("which the corner's reading asked"). The premise is held by convention between two distant functions. `injective.rs:18483`.
- **Q2, sure.** `shared_run` is a one-line body under a doc of about 38 lines that argues about guards living in `graph_read`. A change to `clear` or `apart` will not lead anyone back to it.
- **Q2, unsure.** That doc says the readings of `R` would refuse or hold off an edge's other laps anyway. That makes the reach check look like typing only, while `apart` rests on it. With both checks dropped my fuzz stayed clean over two seeds, so I could not falsify it; the two statements still pull apart.
- **Q3, likely.** Several refusal rows assert `contains("Local")` or `contains("Structural")` on a debug string, so another guard refusing first keeps them green. The pole row is the instance I can show. Class: worth a look over the other rows that read `seam_read`'s error text.
- **Q4, sure.** The `ruled_run` leftovers (MINOR 6). A symbol sweep over `crates/` finds them.
- **Q6, likely.** The sampled check over 74 cells came from a scratch build with no committed register, and 16v1 is disclosed as uncovered without a schedule.
- **Q7, likely.** The slow row costs about 3 minutes. The revolved rod's pair would pin the same reading in 31 s, on a cylinder as well.
- **Prose, sure.** Ragged re-wraps in `chart_regular`'s and `walls_run`'s docs, and in the doc of `a_run_a_turn_long_in_the_cell_is_not_read`.

## Spec deviations

- Reported by the author: the whole solids not measured on the head; 16v1 not sampled; the one-shared half left out and filed.
- Not reported: the wedge row standing in for a both-shared one (MINOR 4); the rod's construction (NOTE 2).

## Rubric

- **Idiom and structure: 4/5.** One property read off the row replaces a list of kinds, and the change is small.
- **Test quality: 3/5.** Good named reds and a real sampled row, but two conditions this unit leans on can be weakened with nothing red.
- **Doc and comment honesty: 4/5.** Limits are mostly disclosed; one universal claim is false and one rename is half-swept.

## Executed, and only read

- **Executed:** the ten author mutants and nine of mine; the 777 `injective::` rows on the unmutated switch build; fuzz over 8 clean seeds; the reach, near-turn, pole, strand and sphere/rod probes; both donut pairs and both donut solids; one rod solid; six rod pairs on the head, and the same six under main's scope. "Main's scope" is a switch in this head, not a build of main. Topo at opt 0, sweep at opt 1, f64, ε 1e-9.
- **Only read:** `certify_pair`'s use of the run, `lens`, the four filed rows, DESIGN `[topology.tiers]` "A side".
- **Not run:** other ε, a real `Interval` body, the committed slow row itself, topo outside `injective::`, any sweep suite.
