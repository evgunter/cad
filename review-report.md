# PR 11050 at 40714eb69b, last review

**Verdict: APPROVE-WITH-FIXES.** 1 MAJOR, 4 MINOR, 5 NOTE.

The cure holds. In about 54,000 `f64` readings of creased polylines against an
exact truth, at the three ε, and 9,600 of smooth and mixed families, no definite
meeting is lost, doubled or misplaced here. Main loses two in the same draws. No
box that closed had a member that refuses. But the cut at the knot, new since the
reviews, makes some poses that main refuses into answers that hide an undecided
corner.

## Findings

### MAJOR 1. The cut at the knot answers over a corner in the band's gap, which main refuses

`walk.rs:437-444` (`Piece::halves`) with `walk.rs:1039` (the first proof of
`strayed`). **DEMONSTRATED**, both operand orders.

- **Pose** (`review_strayed_c_rows::a_corner_in_the_gap_of_the_band_is_not_answered_over`,
  ε 1e-9): the x axis over 5 mm, and a three-leg spline of degree 3 through
  (0.3, -0.8), (0.5, 0.8), (1, h), (3.7, h + 2.7·lean) mm. It crosses the axis at
  0.4 mm, and its corner stands `h` off the axis at 1 mm. With lean 2e-5, the last
  leg 3 times slower than the others and h = 8 zeros, or 10 times slower and h = 2,
  3, 5 or 8 zeros, this head answers one meeting. Leans up to 0.1 do it where the
  last leg is 1e5 times slower. Degree 2 does it too, degree 1 not in this pose.
- **Main** refuses every pose of the row, so the row is green there. It is also green
  here with the cut at the knot taken out, and nothing else.
- **Why**: a leg between two creases is straight, so it now stops whole, 0.56 mm long
  in the traced pose. It gets one polish, held to the span and not to the leg. That
  runs over the corner to the far crossing. The first proof then shows only that the
  leg holds no two points within the *zero*, and the leg is settled, corner unread.
  Main keeps cutting beside the corner and reads the gap (`Escalated`, 1.718e-9).
- **How often** (zigzags of legs from microns to metres): at 1e-9, 4 of 2,858 answers
  here and 0 of 2,654 on main; at 1e-6, 10 of 1,558 against 4 of 1,461; at 1.37e-12,
  2 of 1,432 against 0 of 1,340.
  Hills of a few zeros beside a line, at 1e-9: 2 of 140 against 0 of 156.
- The body names this hole ("Pieces that pass within the band, unread") and says that
  no draw shows it. Draws show it. It names no tracker row for it.
- No box that I drew certifies such a pose: none of these splines closes at all.
- **A lead, not a cure**: cutting at the knot only once a piece's reach is within 64
  escalations keeps all 92 rows that I ran green, this one included. It removes 4 of
  8 such readings in my draws. It loses 83 right answers and gains 22, of about 4,700.

### MINOR 1. Half of the refusals at small legs are spared by one line

`walk.rs:1034`. **DEMONSTRATED.** `r.reach(arc)` charges the whole arc at the
greatest speed of any knot span that it touches. An arc that passes a crease by 1e-10
is charged at the next leg's speed: 0.8 mm for a run of a few zeros in one trace.
Summing the reach over the arc's parts between creases is still a bound, since each
carrier may be run evenly by its own arc length. It turns 71 refusals into answers in
16,000 readings (45 of clusters, 26 of corners), and none of the 71 is wrong.

### MINOR 2. The cost is larger than the body says for corners that nearly touch

**DEMONSTRATED**, each answer lost judged right against the exact truth, but the
three marked:

| draws, ε | readings | main answers | refused here | of those, main answers both orders | gained |
|---|---|---|---|---|---|
| legs of a few to 200 zeros, 1e-9 | 8,000 | 1,481 | 258 (1 hid a corner in the gap) | 119 | 488 |
| the same, 1e-6 | 4,000 | 785 | 149 | 77 | 231 |
| corner by corner, any turn, 1e-9 | 8,000 | 1,090 | 88 | 59 | 523 |
| folds, 1e-9 | 8,000 | 1,084 | 80 (2 were main's losses) | 32 | 72 |
| zigzags, 1e-9 | 8,000 | 2,654 | 0 | 0 | 204 |
| zigzags, 1e-6 | 6,000 | 1,461 | 42 | 40 | 139 |

The gains outweigh it, but the zigzags' gains hold the MAJOR's readings. Every lost
one that I traced has a leg of a few zeros. "In 24 of the 33, main answers both
orders" is not the general rate.

### MINOR 3. Three numbers of the new logic are held by no row

**DEMONSTRATED** by planted faults, all green:

- `walk.rs:1039`, `shown(bound)` for `shown(bound - zero)`: the first proof then
  settles pieces that pass within the zero. That **loses a definite meeting**: my row
  `a_corner_within_the_zero_is_not_lost` is red under it and green on the head.
- `walk.rs:1033-1034`, the bend and the half length each four times too small, and
  `at_crease` reaching to the escalation instead of the zero: all three at once, and
  611 `curve_pair` rows pass.

### MINOR 4. Two sentences claim more than the code does

BY-INSPECTION, and MAJOR 1 shows it. `strayed`'s doc (`walk.rs:1001`) says that both
proofs are right "at every member of a box"; the first drops an undecided reading.
`halves`' doc (`walk.rs:435`) says that which crease or middle is taken "decides
nothing"; it decides which pieces are stopped at.

### NOTES

1. **A refusal can still list fewer meetings than main's** (DEMONSTRATED): zigzags 786
   and 1066 of seed 13 list 0 here and 2 and 1 on main. All four readings end in
   `Exhausted`, at the budget. So the body's reason for listing the strayed pair holds
   but for this way out. For the loft's door it means a contact that is not named.
2. **The listing misleads no reader** (BY-INSPECTION). `census/curved.rs` asks for any
   meeting off a joint, `one_carrier.rs` for any at all, `loft/stacking.rs` for one off
   a shared corner. What is listed is read on both spans, within the zero, from the
   snapped pair, so at an end it is named as that end.
3. **The second proof is a proof** (BY-INSPECTION). The chord bound, the half length,
   and `A` over the arc from the pair to the far end of the piece are right. Across a
   crease `A` is infinite or poison and the length stands. A closed carrier is run by
   parameter inside its span. Planted faults in `A`'s stretch, in the gap and in the
   far edge each turn a row red.
4. Aimed boxes on an ellipse: 185 closed boxes have a member that leaves a reading
   open (234 on main), and none has one that refuses. Main's, not this PR's.
5. The walk ended on every draw, by an answer or by its budget.

## The body's claims

| claim | found |
|---|---|
| Main loses the fold, this does not | holds; my folds show two more on main |
| Ends on an interior corner: 6,000 of 6,000 answer | reproduced, 6,000 of 6,000 |
| No answer lost, doubled or misplaced | holds in my draws |
| "No draw shows" pieces in the band settled unread | **false** (MAJOR 1) |
| A refusal lists what main's does | not at the budget (NOTE 1) |
| Each part undone turns a row red | holds for the seven I tried: cut, crease read, listing, open held refusal, both proofs, finer cut |
| Boxes not drawn again | drawn here, below: no refusing member |
| Five slow reds are main's | checked one, the far conic's graze: red with main's `curve_pair` too, the same counts at both filed seeds |
| 9 % more time; the suites; clippy; the 33, 179, 249 and 307 | not checked |

**Rows, each part taken out**: the cut at the knot: the corner's and the
quadrant's. The read at the crease: the arc's rounding. The listing:
`a_pair_that_strayed_onto_a_meeting_finds_it_and_refuses`, a unit row, and none of
the loft's was run. The open held refusal: its own row. First proof: the two edges
that leave a joint. Second: eight rows. Finer cut: the wild row and the abutting
spans.

**Boxes against members**, 23 or 21 members a box: 1,197 closed of 5,223 (clusters,
creased splines among them, 1e-9), and 127, 80 and 100 closed of mixed draws at 1e-9, 1e-6
and 1.37e-12: no member refuses or answers otherwise. Of boxes about a corner of a
plain polyline none closes at the three ε, here or on main (main at 1e-9 alone).

## Style

- **`walk.rs:944-948`** (sure). A place that repeats is skipped after `at` has read
  both its places, and the two records are thrown away, where every other way out
  supersedes them. A stop whose pair strays reads its places three times, though the
  three ways often give one place.
- **`walk.rs:928`, `read_polished`** (likely, matters most). Three `&dyn Fn` ways, a
  list of places read, `first`, an `unreachable!` and two ways of superseding, to say
  "try three places". The ways could be data.
- **`walk.rs:64-66`** (sure). "As it was polished, or snapped to a span's end or to a
  crease, one has to be shown to" cannot be read alone, and the lines were not wrapped.
- **`walk.rs:907-908`** (likely). `at_crease` takes the first crease within the zero,
  not the nearest. Its doc says "the crease".
- **`docs/predicate-dimension-audit.md`** (unsure). `AtCrease` is a new margin in
  metres and has no line. Several older names of the enum have none either.
- **`work/shell/a-polished-pair-in-a-found-meetings-ring-is-dropped-unread.md`**
  (likely). Still open at P1, though its cure is said to be here. Close it, or say
  what is left: the hole of MAJOR 1 could be that.
- **`joint_rows.rs`** (unsure). `spline`, `counts` and `along_x` look like helpers that
  its neighbours have as well.

Questions exercised: Q1 (lightly), Q2, Q3, Q4, Q5, Q7.

## Run, and not run

Run: `geom-brep` library tests only, by the probes `review_c.rs` and `review_probe.rs`
(the first review's) and the rows `review_strayed_c_rows.rs`, on this branch. "Main"
is this head with `curve_pair` as at 8c4785e1ff. Fifteen planted faults, against the 90
rows of `joint_rows`, `found_meeting_rows`, `walk`, `polish` and the abutting spans.

Not run: `topo`, `sweep`, `editor-core`, clippy, the gates, `Dual` scalars, driven
leaves, #11002's ten families, the other four slow reds. Rational weights ran at `f64`
alone. Slight false alarms of my first truth at near-parallel crossings were mended,
and the MAJOR's counts at 1e-9 and 1e-6 taken again after it.
