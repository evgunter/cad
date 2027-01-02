# Review of PR 11943: an outline over a box is read by the plane reader as `seg` reads it

Head `5016b6549aba`, base `9a2ec50549ee`. Probes and mutants: `review/probes/`.

## Verdict: APPROVE-WITH-FIXES

0 MAJOR, 5 MINOR, 6 NOTE. I found no false clear. What needs work is the tests and what is said of them: no row holds the stated figures that `profile` hands over, two row docs promise a red that does not come, and the fuzz's `built` states figures for arcs that their checks refused.

**An outage interrupted this review** (28 December to 2 January). Nothing was cut short by it: the unfinished runs were done again or finished after it, at the same head. What I did not do for other reasons is listed at the end.

## Findings

### MINOR 1. No row holds the figures that `profile` states, and a wrong one passes every row I ran. DEMONSTRATED
`crates/profile/src/seg.rs:85-102` (`Landed::LINE`, `Landed::ARC`).

`ARC` changed to `[0, 0]`, `[1, 1]`, `[0, 2]` or `[2, 1]`, and `LINE` to `[3, 3]`, each leave green: `boxed_joint_fuzz`'s line-and-circle row and outline row, `plane_differential`, `round_legs`, and `curve_pair`'s `in_one_plane_rows` and `apart_rows`, at 1e-9 and 1e-6. `[0, 0]` and `[1, 1]` also pass the fuzz row at four times its effort, three seeds each. `[9, 9]` is the first that goes red.

The body says that `[0, 0]` survives the draws and that "the row in point 1 is what holds the figure". It does not. `a_boxed_corner_is_excused_by_what_is_said_of_its_ends` (`in_one_plane_rows.rs:2942`) writes its own figures by hand in `geom-brep`. It holds what the door does with a figure, and not which figure `profile` states. The body calls a figure that is too small a false clear, so the constant needs a row of its own.

A small error here is not shown to do harm: under `[0, 0]` and `[1, 1]` my own draws found no false clear either.

### MINOR 2. Two row docs promise a red that does not come. DEMONSTRATED
`crates/profile/src/boxed_joint_fuzz.rs:260` and `:552`.

- The fuzz row's doc says that it is red where an arc's certificate is not summed into how far two carriers' ends overlap. With the certificate said to be `[0, 0]` it is green.
- The outline row's doc says that it is red where "the two legs' parting line moves with the box (the plate at ±0.1)". With `held_still` (`beside.rs:313`) returning `d` unchanged it is green at 1e-9 and 1e-6, and so is every other row that I ran; the fuzz row also at four times the effort on three seeds.

`held_still` does earn its place: over my 2,880 outlines the reader clears 1,722 with it and 1,655 without. So it is a real gain that no row holds.

### MINOR 3. `built` states figures for arcs that their own checks refused, so the rows do not read what a stored outline gets. DEMONSTRATED
`crates/profile/src/boxed_joint_fuzz.rs:66-72`.

It tries `Consistency::Decide` and, on **any** failure, falls back to `ByConstruction`, which states `[1, 2]`. Its doc names one reason, a box that leaves the check open. Two things follow.

- **Arcs that are refused outright are judged as certified.** In one run of the line-and-circle row (seed 4242, 1e-9), of 121 arcs over a box, 21 (12 circles, 9 ellipses) are refused by `Decide` at the middle of their box and are still handed over with `[1, 2]`. The premise of the row, that the misses are all that the checks allow, is not true of them.
- **The outline row clears an outline that `Profile::validate_guided` refuses.** "half an ellipse on a line" with the chord's semi-axis boxed is refused by `Gate::EllipseLanding` at ±0.001, ±0.01 and ±0.1, before any pair is read, and on main alike. The row boxes that size and passes.

My own harness had the same fallback, and it produced two false alarms before I took it out.

### MINOR 4. The body's table of ellipse sketches holds for constructed loops alone, and does not say so. DEMONSTRATED
PR body, "Sketches with an ellipse arc change now".

Half an ellipse on a line, or on slanted walls, 12 of each, by which sizes are boxed:

| door | boxed | main, ±0.001 / 0.01 / 0.1 | head |
|---|---|---|---|
| constructed (`ellipse_to`), on a line | the height | 0 / 0 / 0 | 12 / 11 / 0 |
| | the half chord | 0 / 0 / 0 | 12 / 12 / 0 |
| | every size | 0 / 0 / 0 | 12 / 10 / 0 |
| | the place alone | 12 / 12 / 12 | 12 / 12 / 12 |
| constructed, on slanted walls | the floor alone | 0 / 0 / 0 | 12 / 12 / 12 |
| | every size | 0 / 0 / 0 | 12 / 11 / 0 |

So the gain is real, and nothing that main validates was lost. But through a table (`Profile::validate_guided`) I saw **no gain at all**, over seven kinds of outline with an ellipse arc, straight and turned. With every size boxed both trees validate none. With the half chord exact, the two validate the same share at every width. For the half ellipse I traced this to its landing check; the other kinds I did not trace.

### MINOR 5. The census loses answers at its door where two parts of one edge share a cut. DEMONSTRATED at the door, no body found
`crates/topo/src/loop_crossing.rs:213-237` and `crates/geom-brep/src/curve_pair/beside.rs`, `apart_past_ends`.

Before, every shared end that the census handed over was taken to be within its zero. Now only an end that `Span::joined` has named is. `Read::parts` names the edge's own vertices and no cut, so the parts on either side of a cut are read as wide as the box.

Input: three splines cut by `parts_that_run_on` into 2, 4 and 5 parts, their place boxed by 1e-8 to 1e-2, at `Interval`. `apart_past_ends` of neighbouring parts says `true` on the base and `false` on the head. At `Sym<Interval>`, and at boxes of 1e-9 and less, both say `true`. The change is toward refusal, so it is not unsound.

I did not reach it from a body: 46 bodies with a spline side that turns back, boxed from 1e-11 to 1e-3, read the same in both trees. Above about 1e-9 the edge's own certificate refuses first. The new doc of `apart_past_ends` does not mention cuts, and a cut is one point of one carrier, so its miss is none.

### NOTE 1. "No outline that `seg` validates was lost" is narrower than it reads. DEMONSTRATED
Body, and `work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md`, "Over a box".

The outlines drawn leave out the plainest: a **rectangle** and an **L**, turned by 0.4 rad. Two of their opposite parallel sides read `Undecided` where `seg` clears them, when the box is wide for the sides: a rectangle of 0.2298 by 0.0587 at about ±0.024, and an L of 0.276 and 0.173. At ordinary size 3 of 59 L's turned at ±0.1 are lost. Main loses 4 of the same 59, so this is not the PR's doing. The switch's row should list it, since the switch rests on that sentence.

### NOTE 2. The answer still depends on order and direction, between clear and undecided. DEMONSTRATED
Of 300 joints over a wide box at 1e-9, two arcs swapped change between clear and undecided in 13; a leg run backwards changes 11 each of line-and-circle and two-circle joints, and 8 where the joint turns with the box. Main has the same kind of change: 13 swapped, and 26, 1 and 34 run backwards. **Never between clear and crossing**, in either tree.

### NOTE 3. `direction_of` swallows an undecided axis. BY-INSPECTION
`crates/profile/src/seg.rs:1079-1084`. `Ok(None) | Err(_)` both go to `UnitVec2::chord`. The fallback is sound. Its doc does not say that an axis whose sign is undecided lands there.

### NOTE 4. A closed row names what the PR removed. BY-INSPECTION
`work/ovoid/the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md:191-193` says "(`OwnEnds`, `beside.rs`)" and "The plane's reader has no such certificate". Both are no longer so. The row is closed and dated.

### NOTE 5. `SketchSpan::arc` has no production caller left. BY-INSPECTION
`crates/geom-brep/src/curve_pair/plane.rs:230`. Only test files call it; `profile` now calls `arc_seamed`.

### NOTE 6. The ellipse rows are thin, and say so. DEMONSTRATED
The slow row with two arcs, seed 4242, passes and clears 6 joints over no box or a narrow one and 1 over a wide one.

## The claims

| | claim | result |
|---|---|---|
| 1 | No false clear over a box | **Held** |
| 2 | The stated figures | **Held**, `MapScalar` not checked |
| 3 | The smooth joint | **Held** |
| 4 | The exact axis | **Held** |
| 5 | The census reads as before | **Broken at the door** (MINOR 5), held from bodies |
| 6 | No outline lost | **Held against the PR's kinds; broken for a turned rectangle and L**, before the PR too (NOTE 1) |
| 7 | Order, frame, reversal | **Broken between clear and undecided**, as on main (NOTE 2); never clear against crossing |
| 8 | No rounding charged | **Held, by reading alone** |
| 9 | Nothing moved at a point | **Held** |
| 10 | The tests can go red | **Broken** for the figures and `held_still` (MINOR 1, 2) |
| 11 | The tables and the gate | Gate **held**. Tables **held in part**: see below |

**1 and 3.** My own population and oracle (`w3_boxes`), each joint judged at 24 members, by corners and at random, at 1e-6, 1e-9 and 1.37e-12, at `Interval` and `Sym<Interval>`, a quarter of them about 1.2 km out:

| joint | drawn | cleared | cleared over a box past the escalation | with a real crossing at some member |
|---|---|---|---|---|
| line, circle's arc | 36,597 | 13,349 | 12,105 | 6,873 |
| line, ellipse arc | 12,186 | 4,207 | 3,533 | 2,169 |
| two circles' arcs | 22,114 | 6,108 | 5,645 | 3,661 |
| ellipse arc, another arc | 8,108 | 1,892 | 1,622 | 1,591 |
| smooth at some members, a crossing at others | 29,517 | 11,630 | 10,237 | 9,780 |

No joint with a real crossing was cleared. The deepest lobe excused is 0.97 of a zero. Two faults were printed in an early run. Both were my harness's (an arc that its checks refuse, and a phase taken from the wrong point), and both are gone from a run of the same seed with the harness mended. The rows before the mending are in the table.

*How far the oracle is shown to work*: with `roots_at` broken three ways it reports 80 to 97 faults in 30 s on a line and an arc. On two arcs no mutant of mine made the reader clear a crossing, so there the oracle is known to see the crossings (last column) but has never had a false clear to catch.

*The least tested*: a sharp corner of an ellipse arc and another arc, over my wide boxes: 789 drawn, 42 cleared, no fault. Nearly all of it is at `Interval`, as such a pair takes seconds to minutes at `Sym`.

**2.** The worst miss that the checks admit, in zeros, over 300,000 draws an ε: a stored circle's arc 1.000 at the start and 1.994 at the stop; an ellipse's 0.02 and 1.004; `circle_for`'s 1.000 and 1.408, run back 1.000 and 1.381. Of 25,000 constructions (centre arcs, `ellipse_to`, two kinds of fillet), each off by up to a zero: at most 0.999 and 1.412. So `[1, 2]` covers all of them and is nearly reached. At 1.37e-12 some starts read 1.00006, which is the rounding of a double.

**4.** `w3_axis`: along `x` and `y`, of both signs, a length of 1e-12 ± 0.5e-12 to 1 ± 0.1 gives the exact axis with the sign that every member has. Where the box reaches zero no axis is taken. I read the code for the rest.

**5.** 9,000 corners with every end named, 3,000 at each ε, each at a point and over a box with and without the plane: no answer at a point moved, none was lost, and 101 corners are newly parted over a box.

**6.** 24 kinds of outline, straight and turned, at five widths, 2,880 in each run. Lost against `seg`: 0 at 1e-9, 0 at 1e-6, 2 at 1.37e-12 (a turned slot and one turned rounded corner, both at ±0.1), 0 with sizes thirty times larger, 3 with sizes fifty times smaller (NOTE 1).

**8.** The figures come from decided margins in metres, `runs_on` compares metres, and I saw no pad for rounding. The count of zeros is the sum of two decided tolerances, so I read it as a tolerance of the model that `[simple.conditioned]` allows.

**9.** 4,536 joints in all, read at `f64`, at an `Interval` point and at `Sym`, and 360 outlines at each ε, validated at `f64`, at a `Dual` and guided at `Sym`: no line differs from the base, and `f64` and `Dual` agree. In the table-door runs of MINOR 4, guiding by another size's record never changed an answer.

**10.** 20 mutants. Caught: figures of `[9, 9]` and `[60, 60]`, a construction that states nothing, `roots_at` taking any or every root or none, the sum of the two figures made their least, the cap removed, `moves_with` off, and the ellipse arcs' `held` unmoved. Surviving: MINOR 1's five, `held_still`, and three that I read as inert (`constructed` stating at `f64` too, `run_back` not swapping the figures, `cut` keeping its figure).

**11.** `from-computed-sites.sh` passes, and is red naming `held_still` without the new line; eight other gates pass. Rounded rectangles, slots, D's and the notched plate go from all refused to cleared, as the body says. The ellipse table is reproduced in kind for constructed loops, and at ±0.1 mine are 0 of 12 where the body has 28 of 60 (sizes differ). I did not rerun the 60-outline table or the 28,800 draws.

## Spec deviations

Reported by the PR: turned corners at ±0.1 are cleared less; a lens of two arcs and segments that cross away from the corner are not drawn.
Not reported: NOTE 1's outlines on the switch's row; MINOR 4's door; MINOR 5's cuts.

## Rubric

- **Idiom and structure: 4.** One bound on the span serves both callers, and `Landed` is a private value that only checks make.
- **Test quality: 3.** An independent judge and a broad draw, but no row pins the figures or `held_still`, and `built` weakens the premise.
- **Honesty of docs and comments: 3.** The body is candid about its limits and its least tested case. Two "Red where" clauses are false, and "the row in point 1 is what holds the figure" is too.

## Style

Exercised: Q1, Q2, Q3, Q4, Q5, Q6, Q7. Q8 gave nothing of its own.

**S1 (Q3, matters most). A figure is stated in one crate and tested in another.** `seg.rs:85-102`, `in_one_plane_rows.rs:2942`. The row that the body offers as the guard of `[1, 2]` types its own numbers. The class is a constant handed through a door whose tests supply their own. `sure`

**S2 (Q3/Q5, matters most). "Red where" clauses that were not run.** `boxed_joint_fuzz.rs:260`, `:552`. These clauses are the repo's way to say what a row is for, so a false one costs the next reader more than none. Two of the clauses I could test are false. `sure`

**S3 (Q3, matters most). A fallback that hides a refusal in a test.** `boxed_joint_fuzz.rs:66-72`. `find_map(... .ok())` makes "the box leaves it open" and "this arc is wrong" one case. The repo's own rule is that failure is loud. `sure`

**S4 (Q5). A rule about shared ends that leaves out one of its two kinds.** `beside.rs`, `apart_past_ends`. The doc says that the caller holds each shared end to be within the zero, and that an end is so where `joined` names it. The census also passes cuts, which nothing names. `sure` that the doc is silent; `likely` that it misleads.

**S5 (Q2). Prose that carries what a type could.** `plane.rs:312` and its neighbours. `landing_within([u8; 2])` takes two bare counts, in the order start then stop, and long comments on the door, on `Landed` and in the README say who may state them. `geom-brep` cannot check them, but a named pair would at least hold the order. The mutant `[2, 1]` passes every row. `likely`

**S6 (Q1). The sketch's `Landed` and the span's `OwnEnd` are two names for one idea.** `seg.rs:85`, `span.rs:275`. One is a pair of counts and the other a count or "as read", joined by a `[u8; 2]`. That may be the right price for the crate boundary. `unsure`

**S7 (Q1/Q4). `SketchSpan::arc` is now a constructor for tests.** `plane.rs:230`. Tests that build by it read an arc's seam in another way than production does, so they test a path that nothing ships. `likely`

**S8 (Q4). A closed row's premises are overturned and it is not marked.** NOTE 4. `sure` of the fact; `unsure` whether closed rows are kept up.

**S9 (Q6). The disclosed gaps have no tracker row of their own.** The switch's row records the undrawn lens and crossing segments as *Not yet*, but not the turned corners at ±0.1 that the body lists. `likely`

**S10 (Q7). I would have pinned each new mechanism with one plain row.** The change adds five: figures, `roots_at`, exact axes, a still line and nets stated from an end. They are mostly held through outlines, which is why one could be disabled unseen. `likely`

## What I executed

- The probes above, on both trees, with 20 mutants under one switch.
- `curve_pair`'s rows, slow ones included: 751 of 751 at 1e-6; at 1e-9 the one red is `two_arc_held_ellipses_through_one_point_meet`, red on main.
- `profile`'s unit and integration tests, run from the built binaries at 1e-9 and 1e-6 with no slow filter, no failure. The slow ellipse-and-arc row ran once, at 1e-9. The line-and-circle row and the outline row also ran at three ε on two seeds of mine.
- One unmutated flake check: a `plane_differential` row that failed once under a mutant failed 0 of 60 seeds on each tree.

## What I did not

- `topo`'s lib tests, `sweep`, `editor-core`, and the remaining `geom-brep` rows; clippy, rustdoc and the full gate script.
- `MapScalar` of a constructed profile to an exact scalar (claim 2).
- The census on real bodies beyond my 46.
- Claim 8 was read and not run.
