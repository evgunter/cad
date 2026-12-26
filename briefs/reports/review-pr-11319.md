REVIEW OF PR 11319

Head fee06ebed3c, merge base a3c1da3fa4f. Rows: `scalar/review-a-crest-beside-a-corner-on-record`, 4078c2560a9 (one new file, one mend to a row, no trailers).

**Verdict: APPROVE-WITH-FIXES.** The two rules hold. No body with a touch or a crossing on nobody's record was told `Ok`, at ε 1e-9, 1e-6 or 1.37e-12. Two things to mend: a row that is red by its own arithmetic (F1), and sound bodies of the same kind that are still refused where the lean is gentle (F2).

All runs are my build of this head with mutant switches compiled in, all off unless named. "Run" and "read" say how each was found.

## Findings

**F1. MAJOR. Run. Sure. The red ring row is red by its own helper, and not by the rule.**
`a_wall_stands_on_a_plane_by_its_least_points.rs`, `lowest_of`: `across = up - axis * axis.z` has the height `1 - z²`. At a lean of 11 ε (rise 22) that is about 1.2e-16 at ε 1e-9, so it rounds to 0 or to twice its value, and the plane is put up to about 11 ε from the ring's lowest point. At 1.37e-12 it is lost whole.
- Taking that height as `|axis.xy|²` makes the row green at all three ε. The mend is on my branch.
- The five poses before it (`clears: false`) are also read against a misplaced plane at 1e-9 and 1.37e-12, so their refusals there showed nothing.
- My own whole rings (R 0.3 to 0.4, r 0.3, corner beside the lowest point) that rise 22, 100 and 1e4 ε clear at 1e-9 through the public door.

**F2. MAJOR for what the PR promises, safe in direction. Run. Sure. On a gentle lean the sound body is still refused with nothing left to record.**
A rod (r 0.5) on its rim and a ring (0.5, 0.2), the corner on record and asked for, its height over the slab as given:

| lean, rad | corner at 0.05 ε | corner at 0.5 ε |
|---|---|---|
| 1e-7 to 1e-5 | refused | refused |
| 1e-4 | sound | refused |
| 1e-3 to 1 | sound | sound |

- That is ε 1e-9. 1.37e-12 is the same. At 1e-6 the leans of 1e-5 and 1e-4 are the same; the gentler ones there are mostly level within the band's gap.
- Cause, by a print in `touch_end`: `cross` refuses with `EndRunRead::Budget`. The run from the trough to the end takes more than `RUN_BUDGET` (64) pieces to certify, `touch_end` is `None`, and the trough is on the edge.
- `trough_held` does not need that run. There the trough and the end are both decided Zero, and a conic's height only rises from its trough to its top. So the edge is in the band from one to the other. If the way along the edge goes over the top, the edge's other end lies between them and has been asked for too.
- Tried as a mutant, "either end of this edge on record holds its trough": at 1e-9 and 1.37e-12 every pose of the table is sound. At 1e-6 what stays refused rises 10 ε or less across. The PR's rows stay green but for F1's; my sunk disc, cylinder, cone, loft and ball stay refused; the 11 rows of `a_touch_on_record_clears_no_more_of_its_wall` stay green.
- The PR's table leans 0.6 rad only, so it cannot show this. No `work/` row names it. If it is not mended here it owes one.

**F3. MINOR. Run. Sure. "A ring is held only where it leans" is pinned by no row, and probably cannot be.**
With F1 mended, `leans` dropped from `low_in_one_piece` leaves the ring row green at 1e-9, and every other row I ran. `circle_between` asks `leans` again and refuses a level ring itself, so the mutant looks equivalent. The row's doc says that it pins this. Either the doc says what does refuse, or the condition is said to be a second guard.

**F4. MINOR. Run. Sure. `census_reads_conic_records.rs:80` and `:157` have the hole that hid the regression.**
Both drop every `CensusUndecidable` and then assert that tier 3′ "confirms the record". At ε 1e-9 the two rows drop 68 findings: 58 pairs of faces and 10 of solids. They would stay green through the same regression again.
In `point_touch_records.rs` three rows still call `findings` alone, with no `unread` beside it: `a_touch_whose_run_passes_over_the_faces_edge_is_that_edges` (560, 567) and the last assertion of the row at 925. `read` does too, and says so. `review_4781_r2_probes.rs:627` drops them from a print only.

**F5. NOTE. Run. Sure. A touch inside an edge is not asked for.**
A leaning ring whose lowest point is beside the circle between its two walls, a radian from its corner: nothing is asked for and it is refused. With the circle's own touch put on record by hand it is `Ok`, with the lowest point 0 to 0.9 of `√(2rε)` aside. So the crest rule works from an edge's touch as well. That the census does not name the record is not this change's.

**F6. NOTE. Run. Sure. A lying cone with its line on record leaves the two solids undecided**, where a lying rod is `Ok`. Nothing here touches it.

## Claims

1. **Held.** Read, and probed. The crest is at `−z` or above, and the touch on record at `+z` or below. The way between them on the carrier stays between those heights, so it is within one zero, and three are needed only for a spline's edge. Corners at −0.9, 0 and +0.9 ε with the lowest point at −0.5 and −0.95 ε were all sound.
2. **Held.** Argued: for any lean, a ring has four critical heights (one least, one greatest, two saddles) wherever R > r. So each piece below a height would need a least point of its own, and there is one. Sampled: 35 pairs of ratio (1.0001 to 8) and lean (1e-3 to π/2), 40 heights each, one piece every time. In bodies: R − r of 0.1, 1e-3, 1e-6, 100 ε and 20 ε, rises of 0.5 ε to 1e4 ε. Those that rise 0.5 and 5 ε are refused, and 22 ε and up clear. Those sunk 5 or 100 ε are never `Ok`.
3. **Held by reading, partly run.** Where the way meets a boundary edge its height is at most `z`. That edge then descends to an end or a trough that has been asked for, on every loop. A lone vertex, a seat, a trough and a spline each do this in `boundary`. Run: a ring's two walls, a ball's wedges, a ball with a small cap. **Not run: a wall with an inner loop beside the crest.** The boolean refuses to bore the ball there, and the revolve does not finish the bored one.
4. **Held.** `held_on` takes only records with this `F`, and those lent by a face confirmed against `F`. Run: a groove and a gap between two slabs, both narrower than the band's patch, the pole over one top and the crest over the other: never `Ok`, with either record. The corner on record with the slab's bottom is the PR's own row.
5. **Held.** `restated` takes the carrier by the same two steps, and each `None` stays `None`. Both read the band's zero. They differ in what they certify, which is F2.
6. **Held.** Ball, ring, disc, cylinder, cone and loft pushed 2, 5, 9, 11, 20 and 1000 ε, the corner on record both asked for and put there: all refused, at all three ε. By 0.5 and 0.95 ε all are sound. Also refused at any depth past the band: a ball by a hole's edge, a rod's oblique end, a lying rod and cone. The 11 rows of `a_touch_on_record_clears_no_more_of_its_wall` pass at all three ε. The two-foot plate is the PR's own row. I did not build one torus that touches by its outer circle at two places.
7. **Held for the six shapes I drew**, by a generator of my own (a low point and its normal, the lean, size, place and turn at random): 10 poses each at each ε, 180 in all, every one sound with one record. I did not redraw the spline tube's keel. Shapes not in the table: a rod's end cut aslant three ways, 72 of 72 sound at 1e-9; a lying rod, sound with its corners and its line, and refused with the corners alone; a lying cone, F6. I built no ellipsoid of a spline.
8. **Held, but for F1 and F3.** Beside the row that is red already:
   - a crest cleared whenever anything is on record: red at the ball past the band or on another face;
   - a crest never on record: red at three rows;
   - the wrong end: red at 12;
   - the old trough rule: red at 11;
   - a crest below the plane cleared: green in this PR's rows, red at two of PR 11219's, `a_ball_that_dips_beside_its_corner_is_never_sound` among them;
   - a spindle let through as a ring: green everywhere I ran. The type answers the ratio, so nothing pins that arm;
   - `leans` dropped: F3.
9. **Falsified in part**: F4. The helper's new twin `unread` names what is dropped, and the rows that use it now pin it.

## Style
Questions exercised: Q1 to Q8.

Most worth a look:
- **S1 (Q1, sure).** `left` in the new file is the loop "record what is asked for until nothing more is", which is written again at `a_touch_on_record_clears_no_more_of_its_wall.rs:219`, and in two `step-import` files (`a_rim_that_comes_back…:77`, `a_rim_on_uneven_weights…:67`). My own rows add one more. It is the instrument that found this bug and has no home.
- **S2 (Q1, likely).** Two rules now say whose an edge's lowest point is: `touch_end`'s certified run, and the heights that `stands_on` has just decided. F2 is where they part.
- **S3 (Q4, sure).** The module page is longer than it was, 56 lines from 53. It is in the present tense and says what the code does. It does not say that a run too long to certify is refused, and *What it does not read* is where that would stand.

The rest:
- **S4 (Q2, likely).** `crests_held`'s doc is longer than its body, and holds the argument for a `bool` that its caller computes. The argument and `joined` are in two functions, and nothing ties them.
- **S5 (Q7, likely).** `joined` is handed to `crests_held` for cylinders, cones and spindles, where it is always false.
- **S6 (Q7, unsure).** `leans` is decided twice for each ring, in `low_in_one_piece` and `circle_between`, so it goes on the decision log twice.
- **S7 (Q7, sure).** `OnPlane` carries `plane` only to hand it to `trough_held`. `boundary` and `touch_end` take pairs as one argument, which reads as a way round the argument count.
- **S8 (Q3, likely).** `a_touch_joined_to_an_edges_end_is_the_end_vertexs` picks its case by matching the string "the ball". The expected lists are then built by a closure and a five-arm match, which is hard to check by eye.
- **S9 (Q6, sure).** The keel's refusal is disclosed and has a row. That row asks whether `touch_end` would answer for a spline edge and leaves it untried.
- **S10 (Q8, unsure).** `point_touch_records` runs the whole gate up to three times a pose, through `findings`, `unread` and `all_findings`, for one list of findings.

## What I ran
- The PR's three files together, bar `a_join_hands…` (not singled out): 33 of 34 green at 1e-9, the one red being F1. The mended ring row at three ε.
- 11 mutants over those three files at 1e-9. Two of them, "below the plane" and "either end", also over PR 11219's rows and my sunk bodies.
- 21 rows of my own, most at three ε.

One sort of refusal I first met was my own: a body leaning out over a 4 × 4 slab's side is refused for the side face. On a wider slab all are sound.

## What I did not reach
The four fast sets, `Interval`, and clippy. My file was formatted and built in a small test binary of its own; I have not built `tests/all.rs` with it on the branch. The mutant switches are not on the branch. The claim that the poses of F2 were sound before PR 11219 is read, not run: the skip that it removed passed any pair with a corner on record.

## Deviations
The keel, disclosed and filed. The ring's unkilled mutant, disclosed: F3 answers it. The gentle lean, not disclosed and not filed: F2.
