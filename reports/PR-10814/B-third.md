# Reviewer B — third read of PR 10814, at 9e9046a68c0

## Verdict: APPROVE-WITH-FIXES

Finding 1 is closed, and I could not break either of the two commits you named. What is left is small: one row over the time bar, and the PR body. **The head also conflicts with main** in the three files that carry this change, so the merged result will need its own look.

Probes: `review/10814-X-third` at `0f998d3c555`. They print and do not assert; `r1(n)` is my switch, off by default, not for main.

## Findings on this head

**1. MINOR. DEMONSTRATED, sure. A new fast row is over the bar.** `corners_of_boxed_directions_answer_as_their_members` takes 392 to 572 ms alone (four runs, idle box, dev build) against 0.25 s, and is not on the slow list in `.config/nextest.toml`. The other new rows I timed are under it: `corners_share_what_their_sweeps_do` 203 to 234 ms, close; `a_pass_in_the_band_off_the_arc_…` 205 ms.

**2. NOTE. DEMONSTRATED. The branch conflicts with main.** The `merge ref` check fails on this head. A trial merge conflicts in `boolean/overlap.rs`, `census.rs` and `touch_arc.rs`. Nothing below speaks for the merged code. Still a draft, so no hosted test has run.

**3. NOTE. BY-INSPECTION, sure of the reading. One edge met at both ends is now always "opposite".** `census.rs`, `Leaving::of`, the `ex == ey` arm: `Round(None)` where the two halves leave different ways. At 029e326 two halves sixty degrees apart or more were read by their directions. For a line, circle or ellipse they are the same thing. For a closed spline edge with a corner at its vertex it is false: the halves can leave at any angle, and `Round(None)` now claims over 120°.
It **cannot be reached today**: `validate::side` gives no departure for a spline, so such a corner is `Unbuilt`. I built one, and the census left it unread. But whoever fills that gap would get a silent wrong order. A sentence at the arm, or reading the two directions there, would do.

**4. NOTE. The PR body is behind.** "One of five things": there are six with `Wide`. "No side is claimed within thirty degrees of the opposite way" now depends on the box. Verification, the mutant count and "Not run: … an interval survey" speak of older heads.

## 1. Boxes: closed
| Survey, 60,000 boxes each | answers denied, 029e326 | now |
|---|---|---|
| the same survey as before, same widths | 33 | **0** |
| new: pairs near 60°, 120°, 150° and 180°, each ray with its own width, ε 1e-9 | 216* | **0** |
| the same, another seed, ε 1e-6 | not run | **0** |

*The old far reading behind a switch in this tree, not the old binary.

**Refusals**, new survey, per about 10,000 boxes a width:

| w | old reading | now |
|---|---|---|
| 0.001 | 2,342 | 2,364 |
| 0.02 | 2,514 | 2,455 |
| 0.05 | 2,643 | 2,630 |
| 0.1 | 4,042 | 5,092 |
| 0.15 | 6,361 | 7,983 |
| 0.2 | 7,669 | 8,868 |

No cost up to 0.05. On the first survey: 41 against 45 at 0.001, 779 against 892 at 0.02, 8,786 against 8,467 at 0.1. Draws differ slightly between runs, so small differences mean nothing.

**The two commits.** I looked for a claim still taken from "not proved" and found none in `of` or `places`:
- near, far, each way round and "about opposite" are each proved, and the rest is `Wide` or `Open`;
- by hand, with `Round(Some)` anywhere in 60 to 180° and `Round(None)` past 120°, the thirds are right: two rays in one third are under 120° apart, so `None` there is a real contradiction and may be passed over.
- By running: 3,000,000 sets of four angles, each pair given at random any claim that is true of it (`Beside`, `Unread`, `Wide`, either `Round`). 2,317,640 answered, **0 wrong**.

## 2. f64: nothing moved that I could see, nothing wrong
48 seeds of 150 draws, at three ε and least radii of 1e5, 120 and 15 ε, on the old binary and the new. The count of right, wrong, unread and unscored answers is the same in every seed. I compared counts a seed, not each answer. **0 wrong.**

## 3. The planted faults
| Fault | Now |
|---|---|
| a corner whose own bounds run together answers | red: `a_corner_of_no_turn_says_nothing` |
| `Open` not refused | red: `an_open_pair_refuses` and the boxed row |
| `shares` takes unread for along | red: `an_unread_run_from_a_touch_leaves_it_unread` |
| a shared run read by tangents | red: `a_shared_run_settles_no_angle` |
| an end not proved inside the arc | red: `an_end_that_may_be_past_the_arc_is_unread` |
| `whole: false` set true | red: `a_near_miss_across_the_carriers_…` |
| the off-arc turn copies | the code is gone, rightly: by hand, a piece whose middle is within half a turn of the arc's cannot be past an end and on the arc a turn round |
| a touch left opposite ways, read by directions | **survives** (fast rows). I know of no pose where the two differ |

`meet` after that simplification: 8,000 draws in both orders at ε 1e-9, 0 missed, 0 reported off.
New faults in the new code all turn a row red: `Wide` taken as far only or as near only, either thirds rule dropped, "not proved far" taken for opposite, and the old far reading.

## 4. Prose: right now
The `ray_order.rs` header, both places in `touch_arc.rs`, and the audit row are fixed and say what the code does.

## What else I ran
The touched fast rows of topo (`arc_end_rows`, `ray_order`, overlap touch, on-vertex) at ε 1e-6 and 1.37e-12: 38 of 38 at each. At 1e-9 the same set and the rest of `arc_interiors`: green.

## Not checked
The merge with main, the slow rows, full fast sets, sweep, clippy, gates, docs, boxed curves beyond the last round's touches, and 