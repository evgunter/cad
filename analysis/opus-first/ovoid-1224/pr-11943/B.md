# Review of PR 11943, "an outline known to a box, read by the plane reader"

Frozen head `5016b6549aba13dfe7a4fd2401c158bc0ffccbf6`, the change
`git diff 9a2ec50549ee..5016b6549aba`. Every `file:line` below is of the frozen head
(`git show 5016b6549aba:<path>`): the working tree of this branch carries my probes and
switched mutants, which move the lines.

**An outage interrupted this review.** A usage limit stopped the session in late December
and it resumed on 2 January, at the same head and under the same brief. What that cut
short is in "What I executed and what I did not": two builds that were queued never ran
before it and ran after it, and nothing that I had planned was dropped for the outage
itself. What was dropped was dropped for time on a shared machine, and is named there.

## Verdict

**NOT-MERGEABLE-AS-IS.**

Three MAJOR, eight MINOR, seven NOTE. No false clear was found: about 76,500 joints of my
drawing, judged by an oracle that is neither reader, had none. The change is sound as far
as I could push it. It does not merge as it stands because the lint gate is red on the
code it adds (MAJOR 1), because the census door no longer reads as before and the PR says
that it does (MAJOR 2), and because the figures whose smallness is a false clear by the
PR's own words are held by no test (MAJOR 3).

## MAJOR

### MAJOR 1. Clippy is red on `held_still`, and the PR says clippy is clean. DEMONSTRATED

`crates/geom-brep/src/curve_pair/beside.rs:320`:

```rust
let long = x.hypot(y).hypot(z);
```

`cargo clippy -p geom-brep --lib --all-features -- -D warnings`, which is the command of
CI's lint pass (`.github/workflows/ci.yml:397-445`), exits 101 on the frozen head with
`use of a disallowed method f64::hypot` twice at that line (`clippy.toml:148`, "the
system libm (D9): libm::hypot"; `crates/geom-brep/src/lib.rs:56` denies the lint). The
base has no `hypot` in that file. The PR body's "Checked" says "Clippy on both crates ...
clean".

Beyond the gate: D9 exists so that a number does not depend on the platform's libm. This
one is a direction that is "chosen and not measured", so a different last place is sound
by the function's own argument, and I found no answer that it moves. It is a MAJOR because
the PR cannot merge with it and the body says that it was checked.

### MAJOR 2. The census door does not read as before: a shared end that nobody joined loses its bound. DEMONSTRATED at the door, BY-INSPECTION in `topo`

On the base, `apart_past_ends` clamped every shared end that it was handed, joined or not
(`OwnEnds::Certified`, base `beside.rs:128` and `:308`, two zeros). On the head the bound is read from the span
(`crates/geom-brep/src/curve_pair/beside.rs:300-304`): only an end that `Span::joined`
named is `Within(1)`, and every other is `AsRead` (`span.rs:275-281`).

`topo` hands the door shared ends that it never joins. `Read::parts`
(`crates/topo/src/loop_crossing.rs:212-232`) cuts a spline edge into the parts that run
on, builds each with `Span::new`, and joins only the first part's start and the last
part's stop; the cuts between stay `AsRead`, and `shared_ends`
(`loop_crossing.rs:185-191`) names them as shared. `pair` passes them to
`census::meet_unlogged_past` (`loop_crossing.rs:452-459`), which asks `apart_past_ends`
(`crates/topo/src/census/curved.rs:847`). `topo` is not in the diff.

What I ran (probe `crates/geom-brep/src/curve_pair/rX_census.rs`, the same source built
on the base and on the head, `f64` and `Interval`):

| shared ends handed to `apart_past_ends` | box | pairs | apart on base | apart on head |
|---|---|---|---|---|
| a wavy cubic spline's adjacent parts, from `parts_that_run_on`, at their cut (60 splines) | none, 3e-9 | 176 | 176 | 176 |
| the same | 1e-7 | 176 | 176 | **0** |
| the same | 1e-5 | 176 | 176 | **0** |
| the same | 1e-3 | 186 | 186 | **0** |
| two legs at a corner, neither end joined | none to 1e-1 | 1,007 | 565 | **176** |
| a circle cut in two, at the cut, not joined | none to 1e-1 | 400 | 282 | **89** |
| two legs at a corner, both ends joined | none to 1e-1 | 2,993 | 1,715 | 1,768 (53 gained, none lost) |

The `f64` column is the same on both sides in every one of the 4,400 + 900 cases.

So over a box wider than the band, two adjacent parts of one spline edge are no longer
shown apart at their cut. They share that point exactly (one carrier, one parameter), so
the base's answer was right and the head's is a loss, not a wrong clear. What `topo` then
does with the pair I did not run (its lib tests are out of bounds here, and the PR did not
run its integration tests): by reading `pair`, the reader is asked for the meeting and a
boxed spline loop that was clear on the base is read through its cut, and is left open
where that reading does not decide.

The door's doc still says the old thing: "Two carriers' own ends there overlap by no more
than the two misses, and **that is taken and not read**" (`beside.rs:117-121`). It is now
read, from `Span::own_within`, and not taken.

The joined corners' 53 that now come apart are the PR's intent (the bound is the base's
two zeros; what moved is the unit held still and the rate in `runs_on`), and none went the
other way.

### MAJOR 3. No test holds the figures that `profile` states. DEMONSTRATED

`crates/profile/src/seg.rs:89` (`LINE = [0, 0]`) and `seg.rs:95` (`ARC = [1, 2]`) are the
figures of point 1. The PR body: "A figure that is too small is a false clear", and "An
arc said to stand at [0, 0] survives those draws ... the row in point 1 is what holds the
figure". It does not. That row, `a_boxed_corner_is_excused_by_what_is_said_of_its_ends`
(`crates/geom-brep/src/curve_pair/in_one_plane_rows.rs:2942`), is in `geom-brep` and
passes its own literals to `landing_within`; it cannot see `seg::Landed`.

Mutants of `Landed::zeros`, all of `profile`'s lib rows, slow ones included, fuzz seed
pinned (`CAD_FUZZ_SEED=0x5eed0001`):

| `ARC` said to be | PR's rows | my probe, 1,500 line/arc + 1,500 arc/arc joints: cleared over the box while the same reader at `f64` on a member meets |
|---|---|---|
| `[1, 2]` (as shipped) | 153 of 153 | 0 and 0 |
| `[0, 0]` | 153 of 153, **survives** | **7** and **2** |
| `[0, 2]` | **survives** | **6** and 0 |
| `[1, 0]` | **survives** | **5** and 0 |
| `[1, 1]` | **survives** | 0 and 0 |
| `[2, 1]` | **survives** | 0 and 0 |
| `[9, 9]` | red, 2 rows | — |
| `LINE = [3, 3]` | **survives** | 0 and 0 |

So a start figure of 0 is too small in a way that a draw can show (a box cleared, and a
member of it read as meeting by the same reader), and nothing in the tree goes red for it.
My geometric oracle counted none of those as a crossing past the escalation outside a
stretch (its `strict` stayed 0), which agrees with the body's "the lobe that it hides is
within the zero and is excused anyway"; the lanes disagree all the same. Whether the stop
needs 2 and not 1 no draw of mine showed: it rests on the argument at `seg.rs:91-95`,
which I read and agree with (claim 2).

## MINOR

### MINOR 1. `a_joint_cleared_over_a_box_crosses_nowhere_else_at_any_member` is red for some seeds. DEMONSTRATED

`crates/profile/src/boxed_joint_fuzz.rs:265-273`. The premise `crossed.iter().all(|&n| n >
0)` is over 150 draws from a seed that is random in each process, and CI runs the slow
rows that a diff adds with no seed pinned (`.github/workflows/ci.yml:753-763`). On the
unmutated head, `CAD_FUZZ_SEED=0x20e75ab152f3b2a6 <profile lib tests>
boxed_joint_fuzz::a_joint_cleared_over_a_box_crosses_nowhere_else_at_any_member --exact`
exits 101 on the premise, `crossed [0, 20, 4]`. That was one seed of ten random ones.

### MINOR 2. The ellipse row has no premise. BY-INSPECTION

`boxed_joint_fuzz.rs:282-284` calls `judged(fuzz::scaled(40), ...)` and drops the counts.
By the body's own words "few sharp corners of an ellipse arc and another arc over a wide
box are cleared at all", so forty draws can pass having judged no clear answer over a
wide box.

### MINOR 3. "Any root for both is caught at once" did not reproduce, and the row named for point 3 does not read `roots_at`. DEMONSTRATED

`crates/geom-brep/src/curve_pair/pose.rs:3943-3968` (`roots_at`). With `.all` made `.any`
(one end of the reach at the meeting taken for both): all 153 of `profile`'s lib rows pass
at the pinned seed, the ellipse row among them, all 750 of `geom-brep`'s `curve_pair` rows
pass but the known red one, and in 3,000 joints of my probe it changed no answer (670 and
541 cleared, as unmutated). With `roots_at` made to say `false` always:
`a_boxed_smooth_joint_is_one_place_and_a_second_crossing_is_not`
(`in_one_plane_rows.rs:2977`) still passes, so neither half of that row depends on the
function; the one row that goes red is `profile`'s
`an_outline_known_to_a_box_is_its_joints_alone` (the slot turned 0.4 rad at ±0.1). The
"both, not one" of point 3 is held by no row that I could make go red.

### MINOR 4. More mutants survive: three in every row of both crates, two in `geom-brep`'s own. DEMONSTRATED

- `Span::reversed` not swapping `own` (`span.rs`, the `own` pair in `reversed`): survives.
- `Span::part` keeping `own` at a cut end in place of `AsRead` (`span.rs:929`): survives.
  This one is the unsound direction (a cut end said to be within a zero of a point that no
  check read).
- `held_still` returning `d` as given (`beside.rs:313-323`): survives both suites, though
  the function's doc and the PR's point 4 say a moving unit loses the corner. In my probe
  it loses 37 of 670 and 20 of 541 clears, so it matters and no row says so.
- `apart.rs:81-103` (`moves_with`) returning `None`, and `roots_at` never: each survives
  `geom-brep`'s own rows and is caught only by `profile`'s outline row.

Killed: the sum made a max in `way_apart` (`two_wide_boxed_legs_are_parted_at_their_corner`),
`own[0]` and `own[1]` swapped in `InPlane::span`
(`a_boxed_corner_is_excused_by_what_is_said_of_its_ends`), `runs_on` without `over` (7
rows in `geom-brep`, 2 in `profile`), `landing_within` ignored (3 and 2), `direction_of`
always the chord (the outline row).

### MINOR 5. The row of point 1 states a false figure in its sound case too. BY-INSPECTION

`in_one_plane_rows.rs:2912-2971`. `an_arc_and_a_line_back` boxes the radius to `[0.99,
1.01]` and leaves the vertex a point at `(1, 0)`. The case asserted as "on its arc, and
said so" (`:2954`) says `[1, 2]` zeros of an own end that is up to a centimetre from the
vertex at every member but the middle. Its two cases differ in how false the figure is,
not in whether it is true, so the row shows that the door obeys what it is told and does
not show where the line between a true and a false figure is.

### MINOR 6. Which is named first decides the answer for two arcs. DEMONSTRATED

`InOnePlane` read of two circle arcs at a joint, over a box: 215 of 6,466 joints (seed 1,
ε = 1e-9) are `Clear` one way and refused the other; 35 of 1,229 at seed 11. A line and an
arc: 0 of 27,024. Read with each leg reversed (`Seg::reversed` through the table, as
`canonical` does), 41 of 1,017 line/arc joints and 5 of 704 arc/arc joints change between
clear and not. Every clear either way was judged, and none was false, so this is what the
reader decides and not whether it is right. The PR claims neither; the brief's claim 7
asks.

### MINOR 7. The design page does not carry the new public door. BY-INSPECTION

`SketchSpan::landing_within` (`crates/geom-brep/src/curve_pair/plane.rs:312`) is public, a
wrong figure through it is a false clear, and `crates/geom-brep/README.md:544-605` ("Two
curves", C5) names neither it nor `OwnEnd`. The same page's *Not yet* at `:566-568` ("over
a box a sound corner near a tangent refuses") is what `roots_at` now answers for a line
and a conic; it was taken off the row's doc and left on the page, and its tracker row is
open and untouched.

### MINOR 8. `direction_of` takes an unread axis for no axis. BY-INSPECTION

`crates/profile/src/seg.rs:1079-1084`: `Ok(None) | Err(_) => UnitVec2::chord(w)`. An
escalation inside `axis_of` is swallowed. It is sound (the chord is the same direction,
read wider), and it is the silent arm that `[loud-failure]` asks not to have.

## NOTE

1. **Lobes just deeper than a zero.** In about 76,000 joints, some 30 clears had a member
   whose two legs stand 1.0 to 1.28 zeros apart between the vertex and a crossing that is
   within 13 zeros of it. The same happens at `f64` members and on the base; it is C5's
   stretch read at the band's edge, not this change.
2. **Clears with a crossing "in the zero" far from the vertex**: up to 2.4e6 zeros from
   it (2.4 mm at 1e-9), the two within the zero of each other all the way. By design (C5).
3. **The body's tables cannot be taken again from the tree.** The harness that drew "60
   outlines of each" and "24 of each" is not committed;
   `an_outline_known_to_a_box_is_its_joints_alone` (`boxed_joint_fuzz.rs:558`) reads seven
   fixed outlines through the reader and never asks `seg`.
4. **Times.** `.config/nextest.toml:5535-5536` says "~20 s" for the three rows; here, on a
   shared box, `profile`'s lib run took 116 to 290 s, most of it those rows, and the
   ellipse row alone over a minute. A lens of two half ellipses turned 0.4 rad, ±0.001 or
   ±0.01, took about 105 s an outline to validate (6 outlines in 617 s and 641 s), and
   the base took as long to refuse them (634 s). The filed row says "a line beside either
   takes a tenth of a second on average": a line beside an ellipse arc over a box took 83
   to 196 s in 4 of my first 31 draws at seed 2, and the base is as slow on the same draws
   (84 s and 148 s where the head took 93 s and 196 s). So the body's "main is as slow"
   holds, and the filed row leaves this pair out.
5. **`Interval` and `Sym<Interval>` over the same box do not answer alike**: of 400
   line/arc joints, `Interval` cleared 86 and `Sym` 160, and `Interval` refused or built no
   segment in 13 where `Sym` found a meeting. Expected of a lane that forgets what a size
   is shared with; no pair of them was one `Clear` and the other a meeting.
6. **`Landed::constructed`** (`seg.rs:107-109`) states `[1, 2]` of every constructed arc
   at an exact witness, on the type and on nothing of the arc. I read each construction
   door and it holds today (claim 2).
7. **`held_still`'s unit is not a unit to the last place** and nothing pads it. It need
   not be: `d` scales `rate` and `over` alike only if it is one vector at every member,
   which it is, and its length is within an ulp or two of 1 against an escalation's worth
   of run. No pad is owed (claim 8).

## The eleven claims

1. **No false clear over a box: held**, as far as I could push it. My oracle
   (`crates/profile/src/rX_probe.rs`: each leg as a closed form in `f64`, walked in 1%
   steps with the extremum read between them, at the box's corners, its middle and random
   members) judged every clear answer. Joints drawn, and cleared, with 0 crossings past
   the escalation outside a stretch, 0 returns into the band, and 0 members that the
   reader itself reads as meeting:

   | pair | ε | seed | drawn | cleared (over a wide box) |
   |---|---|---|---|---|
   | line and circle arc | 1e-9 | 1 | 30,000 | 13,062 (11,141) |
   | line and circle arc | 1e-9 | 3 | 10,000 | 4,208 |
   | line and circle arc | 1e-6 | 5 | 5,000 | 2,274 |
   | line and circle arc | 1.37e-12 | 6 | 5,000 | 2,117 |
   | line and circle arc, 1 km from the origin | 1e-9 | 7 | 5,000 | 2,054 |
   | two circle arcs | 1e-9 | 1 | 8,000 | 2,804 (2,314) |
   | two circle arcs | 1.37e-12 | 8 | 5,000 | 1,772 |
   | two circle arcs, 1 km from the origin | 1e-6 | 9 | 5,000 | 1,907 (1,609) |
   | line and arc, arcs, both orders and reversed | 1e-9 | 11 | 3,000 | 1,211 |
   | an ellipse arc and another arc, both orders and reversed | 1e-9 | 2 | 100 | 15 (14) |
   | an ellipse arc and another arc | 1e-9 | 12 | 450 | 52 (49) |
   | a line and an ellipse arc | 1e-9 | 1, 2 | about 110, two runs cut by my time caps | not tallied; no fault printed |

   Legs a few zeros long, smooth and all but smooth joints, ends stored up to a zero off,
   boxes from a point to a tenth of a metre. **Ellipse arcs are the thin part**: see the
   last rows and "not executed".
2. **The stated figures: held by inspection, unheld by tests** (MAJOR 3). `[1, 2]` is what
   `check_carrier` admits (`seg.rs:1029-1074`: the start within ε of the carrier, the
   landing within ε, so the own stop within 2ε of its vertex); an ellipse arc's carrier is
   anchored at its start and is within `[0, 1]`; `circle_for` bounds each end's distance
   off the circle and the landing by ε, which gives `[1, 2]` either way round, so
   `Round::reversed` may keep it; a constructed arc (`read_back_arc`, a decided centre arc)
   is within `[1, 1]`; an arc classified as a line is `LINE` and exact; a reversed table
   is rebuilt through the same checks. The body's edge, `[1, 1]`, is `Span::joined`'s
   `Within(1)` (`span.rs:898`) and is the base's figure. Lower figures for the arc's start
   give lane-contradicted clears in my probe; see MAJOR 3.
3. **The smooth joint: held for soundness, not held by tests** (MINOR 3). `roots_at`'s
   reach bounds both roots' distance from the foot in metres, and the guard
   (`pose.rs:3070-3076`) answers only where both ends of that reach are in the ring of the
   found meeting. My draws include all but smooth joints with a second crossing from one
   zero to a third of a metre away; none was cleared wrongly. The PR's mutant claim did
   not reproduce.
4. **The exact axis: held.** `direction_of` and `arc_seamed` take `axis_of`'s proof, and
   fall back to the read direction otherwise (MINOR 8 on how). With the axis never taken,
   the outline row goes red (the D along the axes at ±0.1). Turned 0.4 rad, where no axis
   is proved, outlines still validate through the reader more often than through `seg`.
5. **The census reads as before: broken** for shared ends that nobody joined (MAJOR 2).
   Compared: 4,400 corner and circle cases and 900 spline part pairs, base against head,
   each at `f64` and `Interval`. Joined ends: 53 of 2,993 gain, none lose. `f64`: none
   moved.
6. **No outline that `seg` validates is refused: held**, for what I drew. 12 outlines
   without an ellipse (rectangle, rounded rectangle, slot, D, L, bullet, lens of two
   quarters, ogee, plate with a bump, plate with a notch, quarter pie, quarter ring) × 3
   poses × 5 box widths × 10 draws = 1,800 at `Sym<Interval>`: both validate 1,235, `seg` alone **0**, the reader alone 565, neither
   0. Ellipse outlines (half ellipse on a line, a lens of two half ellipses, a slot of
   half ellipses), 6 of each: `seg` alone 0 in the 15 cells that ran before my time cap.
   No kind is lost. On the base, the same 1,440 boxed cells: `seg` 875 as on the head,
   the reader 240, which are the rectangle and the L, and 0 of the 1,200 with an arc; on
   the head the reader validates all 1,440. That is the body's "before: 0" column.
7. **Order, frame, reversal: not a soundness matter, and not invariant** (MINOR 6). Frame:
   every draw is turned and moved at random, one set a kilometre out; the outlines turned
   0.4 rad and moved lose nothing against `seg`.
8. **Nothing charges float rounding: held.** The clamp is `(m + n)` of
   `band.zero_width()` in metres (`beside.rs:300-304`); `runs_on` adds `over` in metres to
   a rate times the escalation's width (`beside.rs:371-378`). The count of zeros is a
   model tolerance, what the arc's checks admitted of its ends, and not a pad for
   rounding. `held_still` rounds and pads nothing, and owes nothing (NOTE 7). The row that
   the PR moved from ±0.1 to ±0.01 at 1.37e-12 (a turn's cosine is a double) is the one
   place where rounding shows, and it is stated in the body.
9. **The lanes at a point: held.** 400 line/arc joints and 400 arc/arc joints (seed 4),
   each read at `f64`, at `Dual`, at `Interval` and `Sym<Interval>` with every box a
   point, and at both over the drawn box, on the base and on the head, the answers
   printed in full and compared as text. At a point all 3,200 answers are the same text on
   both sides: nothing moved. Over the box the only change is refused → `Clear` (81 and
   77 of the line/arc joints at `Interval` and `Sym`, 53 and 53 of the arc/arc ones), none
   the other way and no meeting gained or lost. `Dual` answers as `f64` in all 800. The
   `Interval` and `Sym` lanes at a point refuse 17 of the 400 line/arc joints that `f64`
   answers (14 meetings, 3 clears), and no lane contradicts another; that is the same on
   the base.
10. **The tests can go red: partly.** 18 mutants of mine: 8 go red somewhere, 10 survive
    every row of both crates (MAJOR 3, MINOR 3, MINOR 4). Three that the PR says are held
    are not: an arc said to be `[0, 0]`, any root for both, and a unit that moves with the
    box.
11. **The body's tables and the gate line: partly.** The tables cannot be regenerated
    (NOTE 3). My own seed agrees with their direction: rounded rectangle, slot and plate
    with a bump validate through the reader at every width that `seg` validates and at
    more; the D turned 0.4 rad validates 0 of 10 through `seg` at any box
    and 10 of 10 through the reader. Ellipse sketches at a point validate both ways, and
    over a box through the reader alone: my half ellipse on a line validates 0 of 6 on the
    base at ±0.001, ±0.01 and ±0.1 and 6, 6, 6 on the head (turned 0.4 rad: 6, 6, 3); my
    lens of two half ellipses turned 0.4 rad at ±0.001 validates 0 of 6 on the base and 6
    of 6 on the head. Along the axes my lens validated over a box on the base already, so
    it is not the body's lens. `scripts/gates/from-computed-sites.sh:295`
    lists `held_still`; `GATE_BASE=9a2ec50549ee scripts/run-gates.sh` passes every gate on
    the PR's files (`no-ambient-env` is red in my tree for my own probes' environment
    reads only). `python3 scripts/work.py lint`: 0 problems.

## Spec deviations

Reported by the PR: the corner turned off the axes at ±0.1 cleared less often; the lens
and crossing segments over a box not drawn; PR 11796's NOTES 5 and 6 left; the slow
ellipse read filed; the slot row asked at ±0.01 at 1.37e-12. I take none of these as
findings.

Not reported:

- Clippy is red where the body says clean (MAJOR 1).
- The census's bound did not only move: it went away for unjoined shared ends (MAJOR 2).
  Point 2 of the body says "for the census and the sketch alike".
- "The row in point 1 is what holds the figure" (MAJOR 3), and "any root for both is
  caught at once" (MINOR 3).
- The doc of `apart_past_ends` (`beside.rs:117-121`) and the README's *Not yet* (MINOR 7)
  describe the code before this change.
- A segment with no `landed` is read as before, silently (`meeting.rs:109-113`): a full
  turn, and a constructed arc at a point scalar.

## Rubric

- **Idiom and structure: 3.** The bound sits on the span and one function reads it, which
  is the right shape; but the one fact has four spellings and its figures five homes
  (Style S3), a banned call ships (S1), and `SketchSpan::arc` is left public for tests
  (S13).
- **Test quality: 2.** The fuzz and its oracle are real work and found nothing because
  there was nothing in reach. But 10 of my 18 mutants survive, among them the three that
  the PR names as held; one premise is red by the seed; one row has no premise; the row of
  point 1 tests obedience to a figure and not the figure.
- **Honesty of docs and comments: 3.** The body is unusually open about what was not run
  and what is thin. Against that: "clippy clean", "holds the figure", "caught at once" and
  "taken and not read" are each false at this head.

## Style

Questions exercised: Q1 (both searches run over the touched files, and the data
searched by hand), Q2, Q3 (each new row read assertion by assertion, and run under
mutants), Q4 (the removed `OwnEnds` and the removed *Not yet* searched for in code and
prose), Q5 (module docs of `beside.rs`, `plane.rs`, `seg.rs`, the `geom-brep` README's
"Two curves"), Q6 (the PR body's deviations and its measured tables), Q7, Q8 (read
`beside.rs` 100-420, `plane.rs` 130-320 and 640-760, `span.rs` 260-940, `pose.rs`
2850-3080 and 3900-3970, `apart.rs` whole, `seg.rs` 60-120 and 640-1110, `round_leg.rs`
170-360, `meeting.rs` 80-115, `boxed_joint_fuzz.rs` whole, `topo/src/loop_crossing.rs`
170-470, `topo/src/census/curved.rs` 800-940).

The ones that matter most are marked **(top)**.

S1 **(top)**. `crates/geom-brep/src/curve_pair/beside.rs:313-323` (`held_still`). A unit
is made from the middles of an enclosure by `f64::hypot`, the platform's libm, in a file
that DESIGN `[scalars]` and `clippy.toml:148` hold to the pure-Rust `libm`. It is also the
MAJOR 1 on the correctness side. Beyond the lint: the function is a third way of making
"a unit near a direction" in this module (`normalize` two lines above it, `from_place` of
a quotient here), and the result is not a unit to the last place, which every reader of
`d` below it takes it to be. Confidence: sure. Class: any other new `from_place` step that
computes its place with `f64` methods; I looked only at this one.

S2 **(top)**. `crates/geom-brep/src/curve_pair/beside.rs:113-121` against
`crates/topo/src/loop_crossing.rs:212-232`. The door's new paragraph says "each shared
end is one that a check has read within the zero of its vertex ... a span's ends are so
where `Span::joined` names them", and "that is taken and not read". After this change it
is no longer taken: it is read from `Span::own_within`, and an end that nobody named is
read as the numbers say. The one caller that passes shared ends that it never joins (a
spline's cuts) was not swept. This is MAJOR 2; as style it is Q4's second case, the code
drifted from what the sentence still says. Confidence: sure.

S3 **(top)**. `crates/profile/src/seg.rs:85-116` (`Landed`), `crates/geom-brep/src/curve_pair/span.rs:275-281`
(`OwnEnd`), `crates/geom-brep/src/curve_pair/plane.rs:145-146` (`InPlane.own: [OwnEnd; 2]`),
`span.rs:292-294` (`Span.own: (OwnEnd, OwnEnd)`), `span.rs:890` (`joined`, the literal `1`),
`plane.rs:312` (`landing_within`, any `u8`). One fact, "how many zeros an own end may
stand from its vertex", has four spellings and three doors, and its figures are written in
five places that nothing ties together: `Landed::ARC`, the literal in `joined`, the
literals in six rows of `in_one_plane_rows.rs`, the PR body's table, and the README of
`profile`. The row said to hold the figure passes its own literals to the door, so it
cannot see `Landed::ARC` change (MAJOR 3). Confidence: sure.

S4 **(top)**. `crates/geom-brep/src/curve_pair/in_one_plane_rows.rs:2912-2971`
(`a_boxed_corner_is_excused_by_what_is_said_of_its_ends`). The case asserted as the sound
one, "on its arc, and said so" (line 2954), boxes the radius to `[0.99, 1.01]` and leaves
the vertex a point at `(1, 0)`, so the arc's own end is up to a centimetre from the vertex
at every member but the middle one, and the figure `[1, 2]` is as false there as the fifty
of the next assertion. At the member of radius 0.99 the line does cross the arc a
centimetre from the vertex. So the row's positive and negative cases differ in how false
the figure is, and not in whether it is true. Confidence: sure. Class: the two other new
rows that say `landing_within([1, 2])` of an arc whose radius is boxed and whose vertex is
not moved with it (`in_one_plane_rows.rs:1451-1458`).

S5 **(top)**. `crates/profile/src/boxed_joint_fuzz.rs:263-274`. The premise
`crossed.iter().all(|&n| n > 0)` is over 150 draws with a seed taken from the clock, and
it fails for some seeds (MINOR 1 has one). A premise that can be red by the draw is a
flake in the slow set that the PR's own CI step runs. Confidence: sure.

S6. `crates/profile/src/boxed_joint_fuzz.rs:282-284`. The ellipse row calls
`judged(fuzz::scaled(40), ...)` and drops what it returns: no premise at all. Forty
draws at the shipped effort, of which "few ... are cleared at all" by the PR body's own
words, so the row can pass having judged no clear answer. Confidence: sure. Class: Q3's
"premise that leaves out the failing case".

S7. `crates/profile/src/boxed_joint_fuzz.rs:68-72` (`built`). Where a segment's checks do
not decide over the box, the segment is built `ByConstruction`, which at an exact witness
states `Landed::ARC` of an arc that no check passed. The fuzz then tests the reader on a
figure that the product would never state for that input (a table's arc is always
`Decide`), and nothing counts how many draws went that way. In my population about a
fifth of the boxes do (6,137 of 30,000 in the largest run). Confidence: likely.

S8. `crates/profile/src/boxed_joint_fuzz.rs:221-242` (`farthest`). The oracle walks 400
log-spaced steps over eleven decades and sees a crossing only as a sign change between two
of them, both "beside". A lobe that opens and closes inside one step (6.5% of the distance
from the vertex), a touch, and a return into the band without a crossing are all invisible
to it. Mine walks 1% steps and reads the extremum between them, and found nothing more, so
this is a weakness and no hole. Confidence: likely.

S9. `crates/profile/src/boxed_joint_fuzz.rs:299-300`. `let off = [0.0, 0.5, 0.95][rng.below(3)];`
is written twice, the first shadowed at once: a draw is spent and thrown away. Confidence:
sure.

S10. `crates/profile/src/boxed_joint_fuzz.rs:204, 308, 439`. Every drawn ellipse has
`principal: UnitVec2::exact_x()` and a ratio in 0.3-1.7. No slender ellipse and no
ellipse off the axes is in the joints row; the outlines turn theirs by 0.4 rad only.
The brief's "slender ellipses" are not in the PR's population. Confidence: sure.

S11. `crates/profile/src/boxed_joint_fuzz.rs:366` and `:377-392`. One width `wide` boxes
the vertex, the first size and the second alike, and the members judged are the four
corners, the middle and four more of the two sizes only. A box that is wide in one size
and a point in the other, and a vertex that moves, are not judged apart. Confidence:
likely.

S12. `crates/profile/src/seg.rs:1079-1084` (`direction_of`). `Ok(None) | Err(_) =>
UnitVec2::chord(w)` takes an escalation of `axis_of` (its sign reading left open) as
"no axis", silently. DESIGN's `[loud-failure]` reads the other way, and the caller has no
way to know which arm ran. It is sound, since the quotient is the other spelling of the
same direction. Confidence: likely.

S13. `crates/geom-brep/src/curve_pair/plane.rs:228-232` and `:241-262`. `SketchSpan::arc`
now has no caller outside tests (`meeting.rs:102` calls `arc_seamed`); it stays public
beside the door that replaced it, and eight rows still read through it. Two public
constructors of one span, one of them only a test's. Confidence: sure.

S14. `crates/geom-brep/src/curve_pair/pose.rs:3943-3968` (`roots_at`). The circle's level
along the line is written out here in metres (`w·w − r²`, `w·u`, `1`) beside `along_line`
(`pose.rs:2871`), which gives the same three for any conic in the conic's own units, and
the comment explains why the copy is needed (a form that cancels over a box of radii).
That is a comment reconciling two spellings of one rule (Q2), and `line_clear_of`
(`pose.rs:2858-2866`) has a third bound on the roots from the same three numbers.
Confidence: likely.

S15. `crates/geom-brep/src/curve_pair/pose.rs:3070-3076`. The new arm returns
`Pose::Generic(Vec::new())` from the middle of a `match` whose other arms build
`(Harmonic, Root)`, under a guard that calls a function with a side effect on the log
(`open.passed(...)`, `pose.rs:3963`). An early return out of a guard is how I would not
have done it. Confidence: unsure.

S16. `crates/geom-brep/src/curve_pair/apart.rs:63-70`. `match (read(None), moves_with(a, b))`
computes `moves_with` whether or not the first reading failed; it is only used on
`NotShown`. And where the second reading's `pieces` are unread it returns `Unread` in
place of the first reading's `NotShown`. Confidence: sure (the first), unsure (whether the
second matters to any caller).

S17. `crates/geom-brep/src/curve_pair/apart.rs:81-103` (`moves_with`). "Where the scalar
leaves a box less itself wider than the box" is decided by taking `x − x` and comparing
widths, a probe of the scalar's arithmetic to learn which scalar it is. A trait fact
(`T::WITNESS`, or whatever tells `Sym` from `Interval`) would say it. Confidence: unsure.

S18. `crates/profile/src/seg.rs:113-115` (`Landed::round(within: Sign) -> Option<Self>`).
Its one caller (`round_leg.rs:357`) is reached only after `ends != Sign::Zero` returned,
so the argument is always `Zero` and the `Option` always `Some`: a knob that never varies.
Confidence: sure.

S19. `crates/profile/src/seg.rs:107-109` (`Landed::constructed`). The figure is stated on
the type's witness and on nothing about the arc: every `ByConstruction` arc at an exact
witness is `[1, 2]`. The doc's reason is an argument about what each construction door
decides (`read_back_arc`'s list), held by convention. I read the doors and the argument
holds today (claim 2); nothing would go red if a new door admitted more.
Confidence: likely.

S20. `crates/profile/src/round_leg.rs:194-200` (`Round::reversed`). "Both of its ends were
read, so it lands on its start as near as it did on its end": the reversed arc keeps
`[1, 2]`. I worked it through and it holds (`circle_for` bounds both ends' distance off
the circle and the landing by one zero), but the sentence is the only thing that holds it,
and `Landed` itself has no `reversed`. Confidence: likely.

S21. `crates/geom-brep/README.md:544-605` ("Two curves", C5). The design page that governs
this code does not mention `SketchSpan::landing_within`, a public door whose wrong use is a
false clear, nor `OwnEnd`. `crates/geom-brep/README.md:566-568` still says *Not yet* "over
a box a sound corner near a tangent refuses, where its root comes out wider than the
band", which is what `roots_at` now answers for a line and a conic; the same *Not yet* was
taken off the row's doc (`in_one_plane_rows.rs:1437`) and left here, and its tracker row
(`work/ovoid/a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe.md`) is
untouched and open. Which of the two is right I could not tell. Confidence: likely (the
door is missing), unsure (the *Not yet*).

S22. `work/ovoid/the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md:192-193`.
"(`OwnEnds`, `beside.rs`). The plane's reader has no such certificate, and still reads the
box's width." `OwnEnds` is gone and the second sentence is what this PR ends. The row is
closed, so it may be meant as history; it reads as the present. Confidence: likely.

S23. `crates/geom-brep/src/curve_pair/span.rs:874-889` (`joined`'s doc) and `:275-281`.
"within `band`'s zero of a vertex its endpoint certificate reads Zero" is now spelled as
the literal `OwnEnd::Within(1)` at `span.rs:898`; the debug assertion beside it checks the
escalation, ten times that, and the doc says so. A premise the door cannot check, on a
public method, with a check beside it that looks like one. The PR's words are honest
about it. Confidence: sure.

S24. `crates/geom-brep/src/curve_pair/plane.rs:303-317`. `landing_within` takes
`[u8; 2]` with no name for which is which; `InPlane::span` (`plane.rs:670-672`) pairs
index 0 with `Start`. A swap is caught by one row in `geom-brep`
(`a_boxed_corner_is_excused_by_what_is_said_of_its_ends`) and by none in `profile`, whose
fuzz at the pinned seed passes with the two swapped. Confidence: sure.

S25. `.config/nextest.toml:5535-5536`. "~20 s profile boxed_joint_fuzz (three rows ...)
(this box, opt 1, four at a time)". On this box at opt 1, three at a time and beside other
work, the three rows took 150 to 290 s as a group and two of them were over a minute each.
The comment is a measurement with no register. Confidence: unsure (my box was shared).

S26. `work/ovoid/a-boxed-ellipse-arc-beside-an-arc-takes-up-to-a-minute-to-read.md:11-13`.
"A line beside either takes a tenth of a second on average." In my population a line
beside an ellipse arc took 25 to 138 s in 6 of the first 76 draws (a line of some tens of
zeros beside an ellipse of half a metre, a semi-axis known to a millimetre or a tenth).
The row's title and its "where" leave that pair out. Confidence: likely.

S27. PR body, "What it changes" (Q6). The two tables (60 outlines of each against `seg`,
24 of each with an ellipse arc against main) are measurements, and the tree has nothing
that takes them again: `an_outline_known_to_a_box_is_its_joints_alone`
(`boxed_joint_fuzz.rs:558`) reads seven fixed outlines through the reader alone and never
asks `seg` or `validate`. The same table is copied into
`work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md:117-138`.
"No outline that `seg` validates was lost" is the claim that the switch will rest on.
Confidence: sure.

S28. `crates/profile/src/boxed_joint_fuzz.rs:54-63` (`param`), `:45-52` (`in_session`).
The sixth and seventh copies of these two helpers in `profile`
(`tests/a_filleted_rectangle_along_its_axes_validates_over_a_box.rs:24`,
`tests/recorded_directions.rs:56,73`, `tests/a_boxed_rectangle_validates.rs:32,40`, and
more), each with its own budget. And `outline` (`:427-`) is at least the third rounded
outline builder (`tests/common/mod.rs:459`, `tests/validated_map.rs:90`). Confidence: sure.

S29. `crates/profile/src/boxed_joint_fuzz.rs` (the `Leg` oracle) against
`crates/profile/src/plane_differential.rs` (the 40-digit oracle that the switch's row
cites). Two oracles for "do these two segments cross away from the vertex" in one crate,
one in `f64` by walking and one exact; the new one borrows `stored_apart` from the other
and nothing else. Confidence: unsure.

S30. `crates/profile/src/meeting.rs:109-113`. A segment with no `landed` is read as
before, silently. Today that is a full turn (handled above it) and a constructed arc at a
point scalar. A future segment kind that forgets to state one would lose every boxed
corner with no row red. Confidence: unsure.

S31. `crates/geom-brep/src/curve_pair/beside.rs:367-378` (`runs_on`). The comment says
why the rate is taken "and not its run over its length". The two are one number at a
point up to rounding, and the answers at `f64` did not move in my replay (claim 9). The
comment is longer than the change and was written with it. Confidence: unsure.

S32. `scripts/gates/from-computed-sites.sh:295`. The new line lists `held_still` as a
`from_place` step, which it is. The gate passes. That the place is chosen and not measured
is argued in the function's doc; I agree with it. Nothing to flag but that the allow-list
grows by one hand-written line for each such step. Confidence: sure.

## What I executed and what I did not

Executed, on the frozen head unless it says base:

- `cargo clippy -p geom-brep --lib --all-features -- -D warnings`: red (MAJOR 1). The same
  for `profile` stops on the same two errors in `geom-brep`; with `--no-deps`, `profile`
  alone is clean (run on my tree, with the switched mutants in it).
- `GATE_BASE=9a2ec50549ee scripts/run-gates.sh`, `python3 scripts/work.py lint`.
- `profile`'s lib tests, slow rows included, at 1e-9: 153 of 153, twice (a random seed
  and a pinned one), and ten more runs of the first fuzz row at random seeds (one red,
  MINOR 1). `profile`'s integration tests, the default set: 961 of 961, 1 ignored.
- `geom-brep`'s `curve_pair::` rows, slow ones included, at 1e-9: 750 pass, the one red is
  `two_arc_held_ellipses_through_one_point_meet`, known and no finding.
- My oracle fuzz, the table under claim 1. My outline differential against `seg`, claim 6.
- The census differential, base against head (MAJOR 2). The answers at a point and over a
  box in four lanes, base against head (claim 9).
- 18 mutants, switched by an environment variable in my tree (`RX_MUT`, every site
  marked): each against `profile`'s lib rows at a pinned seed (the ellipse row only for
  four of them, for its time), against `geom-brep`'s `curve_pair` rows (the ten in that
  crate), and against 3,000 joints of my probe.

Not executed:

- `topo` in any form (its lib tests are too large for this machine's share, and I built
  none of its integration tests), `sweep`, `editor-core`. MAJOR 2's effect inside `topo`
  is by inspection.
- `geom-brep` and `profile` at ε other than 1e-9 through the PR's rows; my own fuzz ran
  at 1e-6 and 1.37e-12 as tabled. Rustdoc. `fmt`.
- **Ellipse arcs at depth.** 550 joints of an ellipse arc and another arc, of which 67
  were cleared and judged; in two thirds of the draws the reader refuses a member at `f64`
  and my harness skips the draw, so the population that reaches the oracle is small. A
  line beside an ellipse arc: two runs (76 and about 31 draws) stopped by my own time
  caps before their tallies, single reads taking up to 196 s; a fault would have been
  printed as it was found and none was, but I have no count of what was cleared. My draws
  do include slender ellipses (a ratio down to 0.04) and ellipses off the axes. The
  ellipse outlines stopped at 15 of 36 cells on the head and 13 on the base. This is the
  least tested part of my review, as it is of the PR's.
- The body's two tables at their own counts (60 and 24 of each): mine are 10 and 6.
- The outage: it stopped the session between the queueing of two probe builds and their
  run. Both were built and run after it. It cut nothing else short; the ellipse runs above
  were cut by my own time caps on a machine shared with other reviews. One run of mine
  after it (1,200 ellipse joints) I stopped myself and ran again at 450, so as to have its
  tally.

The probes are on this branch: `crates/profile/src/rX_probe.rs`,
`crates/geom-brep/src/curve_pair/rX_census.rs`, and the switched mutants (search `RX_MUT`).
With `RX_MUT` unset the code is the frozen head's.
