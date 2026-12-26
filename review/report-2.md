# PR 10788, second reading at `1d72515277`

**Verdict: APPROVE-WITH-FIXES.** The MAJOR of the first report is gone. No MAJOR, 2 MINOR, 5 NOTE. Both MINORs are text: one sentence of a doc comment and one line of the PR body with the row that it names. No wrong answer of the new code was found.

I read the fixes and not the whole again. `7efff1a4fb`, pushed since, adds one tracker row and no code. The PR has no comments and no reviews. "Main" is the merge base, `870463256c`. Lengths are in ε (the band's zero) and `e` (its escalation).

## The five questions

### 1. The MAJOR, and new ways to end an arc wrongly: held

530,366 arcs at `f64`, from my own draws, judged by my own program (exact distance to an ellipse). Seven families are the first review's. Five are new:

- the same shape but for a few `e` on each axis;
- needles `0.3e` to `3e` wide, in and beside larger conics;
- conics that hardly leave the band;
- two long ones side by side;
- two crossing shoulders.

ε was 1e-6, 1e-9 and 1.37e-12, with the escalation at 10 and at 2 times the zero, in both orders.

| What the judge looks for | Arcs |
|---|---|
| an end in the band | 0 |
| an end under 0.99 of what the curve reaches | 0 |
| an end more than 5% past `2e`, or 5% later than the first clear place | 0 |
| a return into the band before an end, or another meeting in the arc | 0 |
| more than a turn, or without its touch | 0 |
| a side said wrong | 0 |

The fast judge (80-bit) flagged 5 arcs of two poses. The 128-bit one clears them: the 80-bit distance failed there. On a twentieth of main's first family alone it finds over a hundred bad ends, so it does see them.

**Can a return into the band be stepped over?** I aimed 480,000 draws at it: a needle lying as a chord of a large conic, so that the way back is narrow beside the way to it. Few give a touch at all, since the pose refuses any extreme of the residual between ε and `e`. By inspection that is why the search is safe: the residual is a lower bound on the distance, so a dip into the band is either a candidate or a refusal. None of the 2,718 arcs that were read depended on the candidates.

**The proved touch first.** The first report's five census poses that were newly wrong are not wrong now: `0#534` reads as sharing nothing, the other four refuse. Head and main give one answer on all 9,669 census pairs compared at ε 1e-9, and on 3,407 at 1e-6, with 10 wrong on each there. No touch that main reads came out `Undecided` in 203,162 readings at `f64`, so the proof costs none.

### 2. Every end past `e` over the whole box: held

No end lies in the band on any curve of any box that I tried: 173,712 arcs, each judged on a member of its box (centres and semi-axes at the box's corners, and for half of one run the directions turned too). Half-widths ran from 0.001ε to 0.45ε, with `e` at 10, 3 and 1.5 times ε.

- **Two circles**, with radii from `0.45e`, nearly equal, and unlike by up to `10⁸`: none in the band, in either order. Over boxes the answers' kinds are main's.
- An end is off `2e` by what the box spreads, as the body says.
- **A line beside a conic** (unchanged code): over 11,315 touches at `Interval` the least end is `1.35e` off, at the narrowest band.
- **By inspection**, both bounds of `RunsBeside::parted` are right: the support line's identity, and `level_clearance ≥ d/φ`.

Gaps in what I ran: a box is judged on sampled members, not on all, and two of the three runs with turned directions stopped early on a box of mine that holds no rotation.

### 3. The ATREST row: the old answer was wrong, and the row holds

Worked out from the row's own numbers, outside the kernel. The point is 0.75ε off the ellipse. Ahead of it the circle first stands `2e` off at `+0.003601` rad.

| | the circle's arc ends, from the point |
|---|---|
| main | `−0.0000078`, before it, with the curve still in the zero |
| here | `+0.0035986` |

So on main the arc ended inside the band's zero, and the point was left out of an arc that it is in. The ellipse then runs 297.4ε inside the circle, which is on the circle's left: `Beside(Positive)` is right.

The row still holds what it was for. With `parts` not asking for the point in both arcs it is red, at the hand-cut half (`Ok(Along)` where nothing should be said). What it lost is that no real pose gives the state: the arc is cut by hand. I know of no pose that gives it now.

### 4. The verdicts that moved: right now, wrong before

I did not have the lane's three draws, so I took my own: 32 touches moved in 203,162 readings, all beside an ellipse whose shorter semi-axis is 0.7ε to 31ε (the body has its three under 6ε wide). In every one, the side that main gives is wrong for one of the two curves at both ends of its arc, and the side given here is right for both. One refusal also carries another escalation's record (`f4#673`, ε 1.37e-12). It is a refusal on both.

### 5. The body against the code

True as far as checked: the mutants for a candidate that ends the arc, the last rise, the rise between strides, one turn, both proofs, each bound alone, the level's middle and its squares, the touch's order; and the two said to turn nothing red, which I ran with the slow rows too. Not true: M1 and M2 below.

## Findings

**MINOR 1. `kind.rs:110-112` says of every curve what is not so of a line** (DEMONSTRATED). The sentence is new: "the first, along it, that stands twice that far off". A line's end is where it leaves the conic scaled about its centre (`line_clear_of`), which beside a thin ellipse is far later. A line that touches an ellipse of `6063.7e × 6.25e` at its angle 5.51773 ends `1929e` off. Main's sentence said "twice the band's escalation or more", which held. The behaviour is main's, and I found no reader that it misleads: the line never comes back to the conic.

**MINOR 2. The rule that a return into the band ends the arc is held by hand-made heights alone, and the body says sixteen rows hold it** (DEMONSTRATED). With `parted.rs:331` taken out, one row of 574 is red (of 654 with the slow ones): `a_return_narrower_than_a_stride_is_looked_for`, whose curve is straight pieces. Two softer forms, a return that answers `None` and one that forgets the rise, turn three red, all `parted_rows`.

- `an_arc_stops_short_of_the_next_meeting` stays green in all three, though its text says "Red where either way runs on into the band" (`parted_fuzz.rs:380`).
- The nearest that I get to sixteen is 19 rows, by ending the arc at any place in the band, which is another mutant.
- The rule does matter on conics: without it 5 of 40,820 arcs run past the next meeting. One is `1.285e4ε × 136.3ε` with `9.192e6ε × 24.28ε` at the default band (draw `x10:1#345`, seed 77), where one arc runs 7.5 times too far.

**NOTE 1. Five more guards that no `curve_pair` row holds** (DEMONSTRATED). Each of these was taken out with every fast row green, and the arcs of 40,820 draws came out bit for bit the same:

- the far side's `None` (`parted.rs:332`);
- the sign of `off`;
- the `HAIR` (`:251`);
- the step back past `least` (`:265`);
- `rim`'s `max(0)` in `coplanar_circles` (`pose.rs:3795`), for which I also drew 4,602 pairs of tiny circles, one inside the other.

The body lists two mutants with no red row, and these are not among them.

**NOTE 2. The candidates change digits and no answer** (DEMONSTRATED). Without them 1,139 of 519,394 arcs differ, and every one still judges right. The body says as much of its own draws. Question 1 gives a reason why they may be unneeded.

**NOTE 3. `Ellipse::distance_below` is on main and does what `parted` does by hand** (BY-INSPECTION). See Style.

**NOTE 4. The first report's MINORs.** The ends far past `2e` are gone. Rows now judge the side before the touch, and the length of an arc.

**NOTE 5. The body's "655 passed"** is 654 by my filter on `geom-brep --lib`. I did not look for the one.

## Style

Exercised: Q1 (near-parallel roles) and Q2 (comments).

- **Q1, likely.** `geom` has `Ellipse::distance_below` (`conic.rs:1721`): a lower bound on a point's distance from an ellipse, outside it and inside, certified over a box, by Newton's steps to the same multiplier, with the same care for a far-centred conic. `RunsBeside::parted` builds its own from two bounds outside and `level_clearance` inside, and `Level::foot` is a second Newton solve of the foot. Both files have a `FOOT_STEPS`, 8 and 40. `geom`'s reads 0.98 of the distance or more at random points, so it may do for the proof and not for the search. The body's "Siblings" does not name it. I did not try it in place.
- **Q2, sure.** `pose.rs:3795`, "No circle lies further inside another than its centre", defends a `max` that nothing I drew needs.
- **Q2, unsure.** The module doc of `parted.rs` says that the candidates are there "so that a return into the band is not stepped over". I could not make one be stepped over.

## What I ran, and did not

Ran, one build at a time: an external crate over both trees (`review/bench2`), judged by `review/judge.cpp`; 27 mutants of my own (`review/mutants-2.patch`) against the fast `curve_pair` rows, four of them with the slow rows; the ATREST row, with and without its mutant; my census probe on both trees; `review/bench2/at.py` for the ATREST geometry.

Did not run: the cost table; topo's, sweep's, step-import's and profile's suites; the rows at other ε; clippy, the gates and the doc gate; the lane's own probes, so its counts are taken as stated. The other scalars (`Dual64`, `Sym`) were not run again.
