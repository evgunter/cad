# Review of the fix pass of PR 11943: an outline known to a box, read by the plane reader

Frozen head `8f46a32e47`, main `5f20fd0494`, previous review head `5016b6549a`. Every `file:line` is of the frozen head (`git show 8f46a32e47:<path>`): this branch carries probes and switched mutants (`G7_MUT=<name>`), which move lines.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 2 MINOR, 6 NOTE. I found no false clear, no lost answer at the census's door, and no path that drops an open reading it should keep. All three MAJORs of the earlier reviews are mended. What is left is words and one narrowed draw.

## Findings

### MINOR 1. The smooth joints are no longer drawn with their ends off, and three texts say that they are. BY-INSPECTION for the code, DEMONSTRATED for what it leaves out
`crates/profile/src/boxed_joint_fuzz.rs:503-506`, against `:256` and the body's "Soundness".

The fix pass gives every arc of the all-but-smooth kind `far = near = (0, 0)`. The same arc is then the other leg's too, so a third of the draws has no miss at all. The row's doc still says "Each end of an arc is stored up to a zero off, in any direction, which is all that its checks allow", and the body says "each end stored up to a zero off". The inline comment gives a reason but the row's doc does not.

The kind left out is the one that `roots_at` decides, and the one where a miss of a zero matters most. I drew it: 2,000 all-but-smooth joints with both ends off, at 1e-9 (1,000 of a line and an arc, 1,000 of two arcs), 384 and 382 cleared over a wide box, no false clear. So the code holds there. The committed row just no longer says so.

### MINOR 2. The switch's row gives two rates for one loss, and its list of what is left open is not whole. DEMONSTRATED
`work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md:138-148`.

The row says that an L turned at ±0.1 is lost "one in some sixty", and two sentences on, "Of 220 such L's, 21 are lost", which is one in ten. Nothing says how the two draws differ. Mine, 220 L's each (long side 1 to 2, strips 0.25 to 0.8, any turn): 3 lost at one seed, 8 at another, and 3 and 4 gained. The rate depends on the strips' width, so each figure needs its sizes.

It names `EdgePairPose::Offset`, `Overlap` and a corner's `CarrierRead::Gap`. In mine, 5 of the 12 pairs left open were `EdgePairPose::Tilt`, the two parallel sides 2 and 4. None was `Gap`. Whoever mends the row from that list would leave those.

The rectangle is as the row says: 0 of 220 of ordinary shape lost at ±0.1; at a fifth the size with narrow strips and ±0.024, 2 of 220.

### NOTE 1. The row of the arc's start asserts less than its doc says. DEMONSTRATED
`boxed_joint_fuzz.rs:421-465`. The doc says that the box must not clear and that each member crosses. The row asserts only that the two are segments; the rest comes from `held`, which asks nothing unless the box clears. It is not vacuous today: at 1e-9, 1e-6 and 1.37e-12 all five members read `Crossing`, and with a start of 0 it goes red at each. A change that made the members stop crossing would leave it green and empty.

### NOTE 2. One "Red where" names a case that the row does not reach. DEMONSTRATED
`boxed_joint_fuzz.rs:752`: "where a direction along an axis is read as a vector over its length (the plate at ±0.1)". With `direction_of` always the chord the row is red, but at the D of (1.8, 0.29), ±0.1, and it stops there. Whether the plate is red too I did not see. The other three clauses are true as written.

### NOTE 3. `held` takes the constructed road over the box where the checks leave it open.
`boxed_joint_fuzz.rs:336` and on. Members are all read through their own checks, so the premise holds of them; the box is read as `ByConstruction`. The doc says so. In my draws that is a few per cent of the clears at `Sym<Interval>` and nearly all at `Interval`. How many is not told. BY-INSPECTION for the row.

### NOTE 4. A corner taken from an edge's chart drops what the edge said. BY-INSPECTION
`crates/geom-brep/src/curve_pair/plane.rs`, `SketchSpan::on_chart` and `charted`: `own: [AsRead; 2]`. It is the safe side, and no caller loses an answer that main had. The README's new bullet reads as if each span kept what was said.

### NOTE 5. What "superseded" leaves.
`crates/profile/src/meeting.rs:256-271`. The doc says that a clear pair leaves nothing undecided on the record. `splice_where` drops escalations only; an unread or unanswered mark would stay and make a drive split. That is the safe side, and I never saw one: no clear pair of mine left the record open by `left_open()`, marks included.

### NOTE 6. The body still waits on one run.
"Not seen yet: that `topo`'s `the_parts_of_a_boxed_spline_edge_part_at_their_cuts` goes red". I did not run it either (`topo`'s lib tests were out of bounds). `geom-brep`'s row for the same goes red. The body's "Not in it" says that a lens and two segments crossing away from their corner were not drawn over a box: I drew them, see point 2.

## The seven points

**1. A clear pair supersedes what it left open: held.**
- `splice_where` drops escalations; verdicts and marks stay, so a guided replay still meets every decision that was made.
- Each joint cleared over a box was read again at `f64` at its members: none was anything but clear.
- From the other side, I took `f64` joints that are *not* clear (about 350 members, at 1e-9 and 1e-6) and read boxes about them: none was cleared.
- No clear pair left the record open.
- A refusal or a meeting keeps its readings: dropping either kind turns `a_pair_that_is_not_clear_keeps_what_it_left_open` red. Keeping them for a clear pair turns the outline row red.
- I did not drive a guided replay of another size end to end. That it cannot be led to a clear rests on the above.

**2. No false clear: held.** My own draws and my own oracle (closed forms walked in 3% steps with the extremum read between them). Turned, run backward, both orders.

| `Sym<Interval>` unless said | ε | drawn |
|---|---|---|
| a line and a circle's arc | 1e-9 / 1e-6 / 1.37e-12 | 3,800 / 2,000 / 1,500 |
| two circles' arcs | 1e-9 / 1e-6 / 1.37e-12 | 2,500 / 1,500 / 1,000 |
| a line and an ellipse arc; an ellipse arc and another arc | 1e-9 | 119; 36 |
| an ellipse arc and another arc | 1e-6 | 59 |
| `Interval`: two arcs; line and ellipse; ellipse and arc | 1e-9 | 1,500; 3,000; 3,000 |
| pairs that share no end, and lenses that share both, circles | 1e-9 | 5,000, of which 989 lenses and 1,016 other pairs cleared |
| the same with ellipses | 1e-9 | 73 |

No false clear in any. *The oracle can see one*: with `roots_at` always true it reports 744 in 500 joints. With an arc's figures at `[99, 99]` it reports none, so a wrong figure is caught by the committed rows and not by it.

*The pair asked the other way round*: no clear came of it where either order has a crossing. Without it, the fuzz goes red for answering by order. The one order difference left between clear and undecided was 1 in 2,000 joints at 1e-6 and 1 in 3,000 ellipse pairs at `Interval`.

*One thing to know*: four smooth joints of two arcs are clear, and cross only if the arc is moved to start exactly at its vertex; the lobe is then up to 1.84 zeros deep in the three I measured. The stored curve does not cross. I do not count it.

*Thin*: ellipse arcs at `Sym`, some 290 pairs in all, as each can take a minute.

**3. The census's cuts: held.**
- `topo` has one caller of `apart_past_ends` (`census/curved.rs:860`). It is reached with shared ends from `loop_crossing.rs`, where each is joined or a cut, and from `meet_off_joints`, whose ends come from the same test that joins them. The other two callers share no end. I found no way to the panic. In release an unsaid end is read from the numbers, which refuses.
- `Within(0)` is sound: both parts evaluate one parameter of one curve.
- At the door, 2,880 cases on main and on this head: **every neighbouring pair of parts of a spline is apart again at every box from none to 1e-3**, as on main. Of joined corners 62 are newly apart and none is lost. `f64` is the same throughout.
- `topo`'s integration rows that name `census` or `interval`, less three slow families: 170 of 170.

**4. The figures: held.** `[0,0]`, `[0,2]`, `[1,0]`, `[1,1]`, `[2,1]`, `[2,2]`, `[1,3]` and a line's `[1,1]` each turn `a_segments_own_ends_stand_where_they_are_said_to` red. A start of 0 turns the second row red too. "Red where" clauses tried and true: the cut, the parting line, the smooth joint (both halves), the told ends, the spans' origin, both roots for one in the fuzz. NOTE 2 is the exception.

**5. The fuzz: held, but for MINOR 1.** Eleven seeds, `0x20e75ab152f3b2a6` and 1 to 10: all green. Refused arcs are drawn again and counted, 33 to 77 in a run of 150. No seed cleared a sharp corner of an ellipse arc over a wide box, so the named square corner earns its place.

**6. The merges: held.** I read each `--remerge-diff`. `classify`, `beside.rs` and `plane.rs` keep what main brought, and two of the four merges have none.

**7. Every finding answered?** Yes for all MAJOR and MINOR; notes below.

| finding | answer |
|---|---|
| R2 MAJOR 1, clippy | `libm::hypot`; clippy ran clean here on both crates |
| R2 MAJOR 2, R1 MINOR 5, cuts | said, with a row in each crate |
| R2 MAJOR 3, R1 MINOR 1, figures | two rows |
| R1 MINOR 2, R2 MINOR 3, 4, rows that hold nothing | new rows; `held_still`, `roots_at`, the swap in `run_back` and the cut's end each go red |
| R1 MINOR 3, refused arcs handed over | members go through their checks (NOTE 3) |
| R1 MINOR 4, the ellipse table's door | body says it |
| R2 MINOR 1, 2, premises | summed, kinds drawn in turn, a named corner |
| R2 MINOR 5, a false figure in the sound case | the vertex moves with the radius |
| R2 MINOR 6, R1 NOTE 2, order | asked both ways |
| R2 MINOR 7, design page | README of both crates |
| R2 MINOR 8, R1 NOTE 3, `direction_of` | its doc says it; the arm is as it was |
| R1 NOTE 1, what the switch loses | on the row (MINOR 2) |
| R1 NOTE 4, R2 NOTE 3, 4 | row reworded; the outlines against `seg` are a row; times on the filed row |
| R1 NOTE 5, `SketchSpan::arc` | body: it stays |
| **not answered** | R2's S3, one fact in several spellings (below) |

## Style

Exercised: Q1, Q2, Q3, Q5. Q4, Q6, Q7 and Q8 gave nothing of their own. The two that matter most are S1 and S2.

**S1 (Q5). A row's doc drifts from its draw.** `boxed_joint_fuzz.rs:256`, `:503`. MINOR 1. The exception was written beside the code and the rule above the row was left. The class is a draw narrowed in a fix pass; I looked at the rest of this file and found no second. `sure`

**S2 (Q1). One formula, twice.** `crates/geom-brep/src/curve_pair/beside.rs:440` and `:448`. `rate_along` is the slope less half the greatest acceleration times the run, which is what `least_run`, just above it, computes before it multiplies by the run. The long doc that proves the bound is on one of them only. `sure` of the duplication, `likely` that it matters.

**S3 (Q2). Bare counts whose order is in prose.** `plane.rs:314`, `landing_within([u8; 2])`. Start then stop, with the danger told in comments on the door, on `Landed` and in two READMEs. Both earlier reviews named it. The rows now hold `profile`'s figures, so less hangs on it. `likely`

**S4 (Q1). `Landed`, `OwnEnd` and a `[u8; 2]` between them.** `seg.rs:87`, `span.rs:278`. Still three spellings of one fact, as R2 said. It may be the price of the crate boundary. `unsure`

**S5 (Q3). A row whose claim is asserted elsewhere.** NOTE 1. A reader has to open `held` to learn what is tested. `likely`

## What I ran, and did not

Ran, on a shared box at opt 0 or 1:
- the probes above (`crates/profile/src/g7_probe.rs`, `crates/geom-brep/src/curve_pair/g7_census.rs`, `g7_switch` in `boxed_joint_fuzz.rs`) and some twenty mutants;
- `boxed_joint_fuzz` at eleven seeds; its outline, figure and record rows at three ε;
- `geom-brep`'s rows of `in_one_plane`, `beside_box`, `span`, `meet`, `apart` and `one_spline`: 239 of 239 at 1e-9;
- on the clean head: clippy (both crates' libs with all features, and `profile`'s tests), `run-gates.sh` against main, `from-computed-sites.sh`, `work.py lint`. All clean.

Did not:
- `topo`'s lib tests, so its new row is read and not run; `sweep`; `editor-core`, its new row among them; most of `topo`'s integration tests. Two `topo` runs were cut for time, at one slow row each, with no failure before it;
- the rest of `profile` and `geom-brep`; rustdoc; `fmt`;
- the body's tables, and the ten driven sketches;
- a guided replay end to end (point 1).

Once or twice two of my test processes ran at the same time for under two minutes.
