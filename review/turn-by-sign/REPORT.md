# Review of PR 10881 at 929a56dbe73b5bc677b171b8ece15f4ec59323d6

**Verdict: APPROVE-WITH-FIXES.** No claim about behaviour was falsified.
The fixes are one row (`rows.patch`) and two sentences of the PR body.

Read against its merge base `8a9c9927d`. **The hosted gate has
tested nothing on this head.** `gate ok` reads success, but the PR is a draft
and every test and lint job under it was skipped.
The green suites are the lane's own statement, and I did not run them again.

## The claims

1. **Every read is certified: holds.** `probe.rs`
   `probe_enclosures_hold`: 3000 arcs drawn (rational and not, degree 1 to
   7, 1 to 4 spans; periodic across the seam and off the base turn; spirics
   by the pinch and through the hole; run both ways). 2749 build. At 1, 2,
   4, 16 and 256 pieces each certified bulge holds, in all three components,
   an area taken from `eval` alone (polygons between knots, extrapolated
   twice, to 1e-8), and no length is under the polygon's. An uncertified
   bulge (at 1 piece, 357 of 600 arcs of wide weights) never picks a turn.
   The other 251, periodic, do not build at any count (`SegmentQ::of`), here
   or on main. By inspection the bar is taken off the length at the count
   being read, and the turn is decided again by `turn_past`.
2. **Nothing is newly refused, and no reason moves: holds.** 1050 random
   loops, the same in both trees, at four ε from 1e-3 to 1e-9: lenses and
   strips near the bar, wild polygons that cross themselves, spiric arcs,
   ovals, periodic loops, gaps at the vertices. **Answers, reasons, margins,
   logged verdicts and escalations are identical, byte for byte**
   (`logs/loops_both_trees.txt`): 844 read, 182 `Together`, 14 `Crosses`,
   10 `Uncertified`. None came out `Thin`.
   And the slow rows of `sweep`, below: 7547 reads, each equal to what main's
   ladder says.
3. **Nothing is enclosed twice, and no reading is mistaken for another's:
   holds**, by inspection and by plants. The cells are the sum's own, beside
   its sides and normal, and neither changes. The band enters only through
   `past`, which is not kept. Not keeping a reading, and keeping it in the
   wrong place, are both red.
4. **The choice is recorded as one: holds.** The logged record is the same
   on all 1050 loops. `choose` is off the log, and F65 already says "which
   piece count an area is read at". The enclosed area is judged at the
   interval scalar, so the K sampler, which reads `Probe` alone, has no
   sample of it (by inspection). There are more choices than on main (one
   for each coarse count passed), which the PR body does not say (NOTE 2).
5. **The figures hold in kind.** The lens again, callgrind, 10⁶
   instructions, whole process, `topo` unoptimized, against the real merge
   base and not a switch:

   | apart | base | head | body |
   |---|---|---|---|
   | 1e-2 | 26.6 | 9.9 | 21.4 → 6.5 |
   | 1e-4 | 26.7 | 19.9 | 21.4 → 15.3 |
   | 1e-6 | 106.3 | 99.6 | 91.8 → 85.7 |

   It saves 7 to 17 where the body's saves 6 to 15. I did not take the torus poses.
6. **The rows can go red, but not for two faults that matter**: MINOR 1
   and 2.
7. **The merge kept both changes whole: holds.** `git show --remerge-diff
   1a9177759`: one conflict, in `EnclosedSum::of`. It takes main's `joined`
   pieces and this branch's cells, and the one other edit is `enclosure(16)`
   in main's new row. Dropping the gaps at the vertices turns that row red.

## Findings

**MAJOR**: none.

**MINOR 1. No row holds a coarse count to the ε bar.**
`crates/topo/src/loop_winding/turn.rs` `EnclosedSum::turn_past`.
Demonstrated: with `past` set to zero at 1 and 4 pieces
(`PLANT=no_bar_when_coarse`), or at every count (`no_bar`), all 60 rows of
`loop_winding` and `merge_faces::winding_arm_tests` stay green. So a loop
that a movement within ε undoes would be read, which is the claim the PR
says is unchanged. The gap is older than the PR, but most loops are now
read at the counts that nothing holds. `rows.patch` has a row,
`a_coarse_count_is_held_to_the_same_bar`, red under both.

**MINOR 2. No row says that a plainly turning loop is read at one piece.**
`spline_rows.rs` `a_lens_is_read_at_the_coarsest_count_that_settles_it`.
Demonstrated: a climb that always takes one count past the first
(`PLANT=one_too_many`) is green, since both lenses need 4 pieces anyway. So
the body's "a climb that asks for one too many ... is red" holds past 4
pieces and not at the first step, which is the row's own "done when". The
row in `rows.patch` is red under it. It takes 0.26 to 0.33 s alone, beside
the 0.25 s bar: run it one way round, or put it in the slow set.

**NOTE 1. "So no loop costs more than on main" is not exact** (PR body, by
inspection). A loop with no term at any count now takes 5 pieces more, of
9360 (an edge). Only the sentence is off.

**NOTE 2.** The body does not say that more choices are now asked, nor why
no record moves (claim 4).

**NOTE 3. The slow rows** (`logs/slow_rows.txt`). 565 slow rows of
`sweep::all` named for tori, spirics, ovals, tilts, rings or sections, at the
default ε. A build that also reads each turn by main's ladder
(`shadow.patch`) found 60 that reach the enclosed reader, and no read that
differs. Three rows are red, and one was still running when this was written
(`germ_torus_rods::random_rods_through_the_tube_never_answer_a_wrong_body`):
- `section_ellipse_seam_poses::planes_nearly_along_the_axis_through_a_seam_vertex_split`
  and `verbs_cylsph_opening::a_ball_scraping_the_wall_refuses_at_the_section_pass`:
  neither asks this reader anything, and both are named in rows under
  `work/green/`;
- `germ_tilted_rod::other_spins_and_steeper_tilts_refuse_at_their_germs`: 23
  reads, all equal to main's, and it stops at the interior-loop guard, a
  section's. `work/green/the-tilted-rods-other-spins-row-runs-past-two-hours-at-1e-12-locally.md`
  is open and calls it red at the default ε.

I did not run the three on the merge base. The slow rows of `topo` itself I
did not run: I spent the time on `sweep`, where the booleans are.

## The planted faults

`plants.patch`, chosen by `PLANT`; which rows went red is in `logs/plants.txt`.

| fault | |
|---|---|
| every count taken at once; stops at 16 pieces; starts at 16 (the body's) | red |
| a sum with no term at 1 piece is refused | red |
| a reading not kept; kept in the wrong place | red |
| the middle of a coarse enclosure read as its area | red |
| the gaps at an edge's ends left out | red |
| **no ε bar at 1 and 4 pieces, or at all (mine)** | **green** |
| **one count too many at the first step (mine)** | **green** |
| the area's last word is taken at the coarsest count and not the finest (mine) | green, and harmless: where no count settles it the search answers, and the refusal quotes the search |

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q7. Q6: the one deviation, the length, has
its row. The first two matter most.

- **Two climbs of one shape, side by side** (Q1, sure, older than the PR).
  `loop_winding.rs` `winding_refined` and `turn.rs` `EnclosedSum::turn_past`
  both walk coarse to fine, pass over a rung with no reading, ask whether it
  settles, and fall back on the finest. Each has its own `EnclosureRefine`
  (`LoopWindingRead`, `LoopTurnRead`), and one is a logged decision where the
  other is a choice. The PR changes one and the body names the other as
  "the one other reader", so the split is known and has no home.
- **`count` is an index and `pieces` is a count** (Q7, sure). `turn.rs`
  `counts()` gives 0..6, `at(count)` takes the index, `enclosed(pieces)` the
  number, and the test's `counts` are piece numbers. Both are `usize`, so
  `at(16)` compiles and panics, and `enclosed(1)` for `at(1)` is silently
  another count.
- **`read` is a `Vec` whose length must be the constant's** (Q2, likely).
  `turn.rs` `EnclosedSum::read`: nothing but the constructor ties the two,
  where an array of the constant's length would.
- **The climb in `of` is an `all(is_none)` that works by stopping early**
  (Q7, likely). `turn.rs` `EnclosedSum::of`: read as a test it says that every
  count is tried. That it leaves the finer ones alone is the point of the
  PR, and it is said nowhere.
- **16 is now a bare number in six rows** (Q1, likely). `spline_rows.rs` (five
  places) and `merge_faces.rs` spell `16`, once the first count. It is right
  that they do not follow the ladder, but each states a width that is
  16's alone, and nothing says that the numbers are one choice.
- **"The coarse counts add up to little"** (Q2, unsure). `ENCLOSURE_PIECES`'
  doc states a cost that no register takes again. It follows from the
  numbers beside it, so it is perhaps fine.
- **Doc lines left ragged** (Q2, sure, trivial). `spline_rows.rs` on
  `a_rational_arc_is_enclosed_and_winds` and
  `a_wide_weight_arc_past_a_fast_start_is_decided`: edited in place and past
  100 columns.
