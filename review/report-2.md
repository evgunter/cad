# PR 10614, second reading

Head `3ac4a54be2593696de888788966d7fc9aba4d60b`. PR 10651's part is not read here.

**Verdict: APPROVE-WITH-FIXES. No major.** Both reviewers' majors are gone at `f64`.
What is left to fix is text: one refusal whose advice cannot work, and one rule
that the body and the README leave out. The red row
(`a_boxed_corner_hides_no_crossing_past_it`, ε 1.37e-12) still has to go green by
PR 10651's next push before this merges.

## Findings

### MINOR

**m1. A smooth joint whose two bends agree is refused at every size and every ε, and
all the advice it prints fails.** DEMONSTRATED, sure.
An ellipse arc that runs into the circle of its own end radius is a shape that a person
draws: a cam, a nose, a blend. It is sound (my judge finds no crossing but the shared
corners), and it is refused as `MeetingUndecided` on `EdgePairPose::CoplanarSubSide`.

Input: the quarter of the ellipse 1 by 0.5 from phase 0, joined at (1, 0) to an arc of
radius 0.25 about (0.75, 0), and closed by four lines. What it says:

| ε | Advice |
|---|---|
| 1e-6 | "tighten the tolerance below 3.557e-7 m" |
| 1e-9 | "tighten the tolerance below 2.028e-10 m" |
| 1.37e-12 | "no tolerance a run admits decides this size" |

Each also says "put that corner exactly on both curves". It is on both already.

How near the bends must be (`r24`: 18 loops a cell, 1 cm to 10 m, ratios 0.9 to 0.1; loops
that validate; the partner is a circle, and an ellipse gives nearly the same):

| Partner's radius over the ellipse's own | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| 0.5 | 15 | 18 | 18 |
| 0.9 | 11 | 18 | 18 |
| 0.99 | 3 | 14 | 18 |
| 0.999 | 0 | 6 | 10 |
| 1 | 0 | 0 | 0 |

It is loud, so it need not stop the merge. But the body's "Limits of the reading" does not
have it, and
`work/ovoid/two-ellipses-that-stay-within-the-band-beside-a-joint-refuse.md` is of the sharp
cusp only. That row says that smooth joints "whose bends differ" are answered, and stops there.
Fix: a line in the body, and this case in that row or one of its own.

**m2. The body's "What is left, and why" leaves out the commonest reason, and the README says
the opposite of it.** DEMONSTRATED, sure.
The reader takes two roots as one touch where the curves part by under ε between them
(`crates/geom-brep/src/curve_pair/pose.rs:927-935`). With the corner between the two roots,
the touch is the corner's, and the loop validates though the leg crosses the arc farther on.
`crates/profile/README.md` says that a meeting is excused "only where its stretch took in
nothing else: a second crossing ... is the loop's fault".

One such loop at ε 1e-9, VALID in both lanes. The line crosses the arc 1,018ε from the
corner, which stands 0.46ε inside it. The two then part to 3.9e7ε. A second walk in plain
`mpmath` (`two.py`) gives the same place.

```
E -1.0724224207112918e0 -9.273719692460685e-1 -1.078363197685178e0 -9.367692307119082e-1 -9.473014937020937e-1 -3.203433783142427e-1 6.086391284695837e-2 7.070522339276123e-3 -1.56895333243347e0
L -1.0209580391370412e0 -9.184025481504661e-1
L -1.009475618022561e0 -8.999883567516644e-1
```

I do not call this wrong. The lobe between corner and crossing is under ε deep. Circles
validate as often. Refusing it would refuse a typed tangent corner: about 20 of my 3,360 drawn
loops at each of 1e-9 and 1.37e-12 are this. But it is the author's to say, and
`a_tangent_leg_from_a_corner_off_its_arc_is_no_crossing` holds it for a turn of exactly 0 only.
Fix: name the rule in the body and the README, and give the row a small turn.

### NOTE

- **n1. The second explanation is of ellipse legs too.** DEMONSTRATED. The body says that the
  leg read as its chord is a circle's arc. At ε 1e-6, 7 of my 17 are ellipse arcs that bow
  by 0.09ε to 0.63ε.
- **n2. "Put that corner exactly on both curves" does not say which corner, or how far off it
  is.** BY-INSPECTION. `validate.rs:291-299` prints it for segment 0 with any other segment of
  the loop, neighbour or not. The "if they share a corner" keeps it true.
- **n3. The drawn populations behind the body's tables are not in the branch.** BY-INSPECTION.
  I found no generator or judge for them, so the counts cannot be run again from it.

## The five questions

**1. Are the majors gone at `f64`? Yes.**

| Population | Loops | Validate |
|---|---|---|
| My M1: folds that change side once (`r3`) | 1,727, 2,396 and 2,405 | 0 |
| My M2: three arcs with no width (`r4c`) | 6,000 at each ε | 0 |
| The other reviewer's M1 loop, bows 0.1 to 0.9ε, three and four segments | 8 at each ε | 0 |
| Their far loop, ellipse 40.6 by 126.3 | 1 at each ε | 0 |
| New: a line folded over an ellipse arc, three and four segments | 3,000 at each ε | 0, 0, 2 |
| New: two ellipse arcs that cross beside a corner | 3,000 at each ε | 0, 0, 8 |

The last column is ε 1e-6, 1e-9 and 1.37e-12. The 2 are on ellipses with a semi-axis of 46 m and 266 m, with a lobe of
0.05ε (7e-14 m), which is within some ten last digits of their coordinates. Of the 8, five cross with a lobe under 0.001ε, and
three do not cross but at their corners.

**2. Do the explanations hold? Yes, but they do not cover what I find: see m2.**
My draws: an ellipse arc, a line, circle or ellipse leg back from its end at a shallow angle,
the corner up to 0.95ε off both, 10,000 loops at each ε. "Crosses" is past 10ε from the
corner, and past 10ε deep on some side. The judge is 240-bit, from the curves as the edges hold them.

| | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| Crosses | 3,996 | 4,726 | 5,443 |
| Of these, valid at `f64` | 102 | 83 | 167 |
| — two roots, one touch (m2) | 65 | 77 | 75 |
| — a leg that bows under ε | 17 | 1 | 0 |
| — a crossing 10 to 13ε out | 8 | 1 | 1 |
| — a lobe under 0.02ε, sound by the body's own measure | 12 | 4 | 91 |
| — no reason found | 0 | 0 | 0 |

The same draws with a circle for the host, which this PR does not read when the leg is a line or
a circle: 197, 168 and 260 valid of 4,355, 5,217 and 5,903. One, two circles at 15ε, has no reason
that I found.

**3. Is anything refused that a person would draw? One family: m1.**
135 shapes: halves, quarters, end-on halves, slots, domes, moons, washers, drops, caps, a joint
1° to 15° off smooth, and an ellipse on a circle, at ratios 0.9 to 0.001, 1 cm to 10 m, turned
and moved. With corners as computed, and without m1's shape, those that validate:

| | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| All, `f64` | 1,556 of 1,620 | 1,620 | 1,608 |
| All, `Interval` | 1,500 | 1,620 | 1,547 |
| Ratio 0.1 and rounder, `f64` | 968 of 972 | 972 | 972 |
| Ratio 0.1 and rounder, `Interval` | 968 | 972 | 960 |

At 1e-6 nearly all the refusals are of a shape 1 cm across, where a ratio of 0.001 is 10ε.
With corners typed to ε's last decimal more refuse. Most stop at the arc's own landing check
or at a joint's turn, before any pair is read.

**4. Is "put that corner exactly on both curves" true, and enough? For a crossing, yes.**
I moved the corner of each refused loop of question 2 to the curves' own meeting and asked again.

| Refused as, at 1e-9 | Sound once moved | Validate then |
|---|---|---|
| Crossing | 667 | 667 |
| `MeetingUnread` | 63 | 57 |
| `MeetingUndecided` | 323 | 34 |

At 1e-6 it is 257 of 260, 88 of 113 and 36 of 552. At 1.37e-12 it is 747 of 776, 27 of 31 and
13 of 151. So the words work for a crossing and mostly for an unread pair. For an undecided pair they
seldom do: such a leg is near a tangent, and the band is met wherever the corner stands. They
are last there, after advice that does fit, so I ask no change but m1's.

**5. The body and the docs against the code.** m1, m2, n1 and n3. The rest that I checked agrees:
the first review's stale `seg` header and containment advice are mended, `docs/PATHS-DESIGN.md` marks
the accepted end's gap *Not yet*, and `judge_opposite`'s reason holds on 6,000 draws of `r4c`.

## What ran, and what did not

- `profile` at this head, my probes left out: 928 integration and 133 unit tests pass at 1e-6 and
  1e-9. At 1.37e-12, 927 and 133 pass, and the one failure is the known red row.
- `work.py lint`: clean.
- Not run: clippy, the other crates, the slow set, mutants, a hosted run. The author's 60,000
  draws were not repeated: mine are 10,000 at each ε, from one seed. `Interval` was read on every
  draw, but I sorted only the `f64` answers by reason.

`review/review2_10614.rs` holds the probes. It needs this head's crate and the first review's
`review_10614.rs` with `moved` and `random_loop` public, so it does not build on this branch.
`review/judge.py` is the judge. `why.py`, `recourse.py`, `back.py`, `e2cases.py` and `two.py` made
the tables.
