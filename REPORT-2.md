# PR 10761, narrow read of `fc2cbe621dd`

**Verdict: merge, once a gate has really run on this head.** Nothing in the code has to change first. No crossing was lost, counted twice or put on the wrong side. One cost has come back (part 3), and two texts are out of date.

## 1. The six findings

| Finding | Held? | Evidence |
|---|---|---|
| No gate, and a conflict in the walk | **half** | The conflict is gone. **No test has run on this head in CI**: the PR is a draft, so every test, lint and clippy job is *skipped*, and `gate ok` is green all the same. |
| Row red on some seeds | yes | Seeds 1018 and 2015 pass at 1e-9 and 1e-6, as do 5001, 5002 and 5003 at 1e-6. Not finished at 1.37e-12. |
| Turning constant 4 → 16 not seen | yes | `a_region_is_shown_to_turn_together_up_to_the_lean_that_folds_it` goes red on it, and on either end of the hull not being asked. |
| Answered lines become partial | yes | Seed 1, 5,864 lines, the first review's base against this head: 0 went from ok to partial (it was 1). Cases 749.0 and 1107.1 have their crossings back. |
| Five allowances of `near_line` | yes | Each of N8, N9, N10, N11 and N15 is red on 4 of 4 seeds, at 1e-6 and at 1e-9. |
| `about_parts` answering `None` | yes, by reading | It now falls to the whole walk and is reported. The row for that path uses a span with no end, so `None` from `about_parts` itself has no row. |

`listed`: 481,731 points at 1e-9 and 1.37e-12, none left out.

## 2. The walk after the merges: held

- **`one_to_one`, `cones_apart`, `turn_together`.** The parts are joined before either test, at one scale, so main's scaling by each part's width carries into the turning proof. Leaving that scaling out turns three rows red.
- **`within` clearing `route`** (main's argument: a residual within the zero everywhere could have shown nothing). The PR's new arm could break this, by a member that its own planes read clear. It does not: such a member stands more than 9 ε off along the other normal with one sign, so the box is either clear there or has left that side undecided.
- **The stack's start and grown regions.** A region grows by at most half a cell, and the cells beside each start cell are in the cut, so no region is missing a part.
- **`line_patch_method`** takes the walk's answer as before.
- **Probes.** Against Newton's method: 2,930 lines of seed 1, 0 dropped, 0 on the wrong side, 0 counted twice, 0 unseen. New probe `rv_boxes` (a line as a box against its members): 360 boxes, 2,160 members, 0 read otherwise.
- **Not this PR's, for SPLICE.** A box can answer with nothing left on its record while its members are refused, which `a_boxs_crossings_are_every_members` and `CUT` say has not been seen. Main does the same. Pose: `RV_CASE=6 rv_boxes`, a revolved chart, ε 1e-6, origin ± 6.6e-11, 6 of 6 members refused. The box grows the crossing's cell and so claims its neighbours. Each member reads the cell at once, claims less, and stops on a neighbour.

## 3. New since the review

- **Own planes asked in `Read::Past` only: sound.** Closing takes a cut only where one part is shown to hold the crossing and every other is shown clear. Leaving out a way to show "clear" can only refuse a cut, so the bracket may be longer and never wrong. The region it is handed already holds the crossing. No row of geom-brep goes red if the planes come back in closing. The topo row with the bound of 4 is the only guard, and I did not run it.
- **`piece`, `piece_row`: held.** A first pole off by one turns one row red.
- **`ScrewNet::parts`: held.** It depends only on fields fixed when the net is read.

**MINOR, new: the cost of a refused line is back.** `c86e0dfe9cd` stopped asking the region's own planes in `within`. That fixed the partial line, and it also took away what stopped a grazing line early. With only that put back, the numbers return to the old head's:

| | old head | this head | first base |
|---|---|---|---|
| visits, 5,864 spline lines | 252,780 | 2,121,682 | 3,626,972 |
| lines that run out of visits | 0 | 58 | 104 |
| section's own walk in its sweep, seed 1018 | 8,762 (planes put back) | 64,064 | — |

- It is still cheaper than main's tip (294 lines: 56,785 visits against 145,063), answered lines cost the same visits as at the old head, and rods and springs of 20 turns show no difference beyond noise. So it does not block.
- `a_line_out_through_a_thread_is_read_in_few_regions` now holds only at its pinned seed: 13 of 16 other seeds pass 600 visits (630 to 1,608), where the old head had 0 of 16. `fuzz::pinned` calls that a row fitted to its seed. Raise the bound to what other draws need, or file the cost.
- `the_section_reads_what_the_walk_of_every_turn_does` took 81 to 205 s here in release with other work running, against about 20 s for the old one. Its own Newton starts are part of that.

**Out of date.** The PR body still says that own planes read a region "within the band", still has the bracket as an open question, and its runs and timings are of `9c37cf35e9`. The entry in `work/splice/log.md` tells the gain and not this cost.

**Not run:** full suites, clippy, the topo row, `Dual` and `Sym`, long rods at 40 turns. Timings were taken on a busy 4-core machine, so I rest on visits.
