# Review of PR 11796: the plane reader answers the corners and clear pairs that it refused for their carriers

Frozen head `166c74468de47725d18449fc799e162f29ae4a1c`, change `git diff 76b80b8289..166c74468de4`.
Reviewer q9. Probes, mutant switches, oracle and results are on this branch
(`review/q9/`, `crates/geom-brep/src/curve_pair/review_q9_probes.rs`,
`crates/profile/tests/review_q9_probes.rs`). The PR body was read again before this was
written: it had not changed, and the PR has no comments.

## Verdict

**APPROVE-WITH-FIXES.** No MAJOR, 5 MINOR, 9 NOTE, 17 style findings.

I could not make the reader give a wrong "clear". Over 45,000 readings of my own
population, 2,630 newly answered pairs of the differential's draws at my seed and 750
smooth-joint loops, every newly answered pair parts and every newly validating loop is
simple, by my own oracle and, where that flagged one, in 40 digits. The fixes are on the
other side: one of the PR's four changes (`roots_from`) can be deleted with every row
still green, the row that says it holds it no longer does, and the new wording of the
smooth-joint refusal is given to loops whose two curves cross again far from the joint.

A stricter reader could rank M1 as blocking. I did not, because what I measured of
`roots_from` is sound and the gap is in the rows.

## MINOR

**M1. No row holds the corner's root (`roots_from`), and the row that says it does stays
green without it.** DEMONSTRATED.
`crates/geom-brep/src/curve_pair/pose.rs:3036` (the call), `:4783` (`roots_from`),
`:4832` (`named_in`); `crates/geom-brep/src/curve_pair/in_one_plane_rows.rs:1912`.
- With `roots_from` switched off (`Q9_MUTANT=5`), at 1e-9: all 692 of `geom-brep`'s
  `curve_pair::` rows give what the head gives (691 pass, and
  `two_arc_held_ellipses_through_one_point_meet` fails as on main), all 140 of
  `profile`'s lib rows pass, and all of `profile`'s `tests/all` pass (959, and its
  sub-process rows). `results/mutant5_wide.txt`, `results/wide_rows.txt`.
- `a_boxed_corner_of_a_short_line_is_the_corner_alone` says "Red below about a
  centimetre at 45° where the roots are read from the carriers alone"
  (`in_one_plane_rows.rs:1909`), and the spec row says it "holds it" (row, line 78). At
  the head it is green with the roots read from the carriers alone. It is red only with
  the spans' reading switched off as well (`Q9_MUTANT=25`, `results/mutant25.txt`): the
  PR's later change answers those pairs after the refusal.
- Its two roots swapped (mutant 6), `named_in` skipped (7), and `f64` taking the corner's
  reading in place of the carriers' (8): all three leave the PR's rows green too
  (`results/mutants.txt`).
- The change is not dead. In 3,000 of my pairs over three boxed lanes, 69 of 9,000
  readings are answered with it and refused without it (51 clear, 18 a meeting), none of
  them wrong by my oracle but for the five of N5.

**M2. The smooth-joint refusal's new words are said of loops whose joint curves cross
again.** DEMONSTRATED. `crates/profile/src/validate.rs:308` (`SMOOTH_JOINT_ENDING`),
`:2201` (where `smooth` is set).
- My loops `l38` (ellipse arc into ellipse arc, equal bend, same way, end radius 0.43 m)
  and `l88` (ellipse arc into its own circle of curvature, 0.76 m), at 1e-6, 1e-9 and
  1.37e-12: `MeetingUndecided { smooth: true }`, "They are on one tangent at their
  corner, and may run too close there to be told apart. Recourse: change the radius that
  one has there by a per cent or more". In both, the second curve runs round 5.3 and
  5.7 radians and crosses the first again 0.68 m and 0.054 m from the corner
  (`review/q9/data/loops_1e-9.meta`, checked by a change of side along the whole span).
  The loop is not simple, the trouble is not at the corner, and a per cent of radius
  does not remove it.
- 2 of 250 loops at 1e-9, 3 at 1e-6, 2 at 1.37e-12 cross and get these words. The
  refusal itself is safe. The
  body's "What is left of that refusal is the fold along one tangent" is not all that is
  left: `smooth` is set for any tangent joint whose pair is undecided, whatever it is
  undecided for.
- `a_smooth_joint_of_any_two_bends_validates_unless_its_arcs_cross_again`
  (`crates/profile/tests/ellipse_pairs.rs:1214`) asserts `is_err()` alone of the loop
  that crosses again, so it does not show which refusal that loop gets.

**M3. Six *Not yet* marks and notes still link the row that this PR closes.**
BY-INSPECTION (`git grep` at the head).
`crates/geom-brep/src/curve_pair/pose.rs:984`,
`crates/geom-brep/src/curve_pair/in_one_plane_rows.rs:1438` and `:2100`,
`crates/profile/src/plane_differential.rs:56`, `crates/profile/src/seg.rs:5305`,
`crates/profile/tests/rejections.rs:49` all point to
`work/ovoid/the-plane-reader-refuses-corners-and-pairs-that-seg-answers.md`, closed
here. What they mark (a boxed root as wide as its box) is still not done and has the new
row `a-boxed-corners-own-root-could-be-excused-by-the-depth-of-its-lobe`. Only the README
was moved to it. CLAUDE.md asks for a *Not yet* to link its tracker row, so that whoever
finds the rule finds the open gap.

**M4. Four more things that the PR states have no row that goes red.** DEMONSTRATED
(`results/mutants.txt`: the PR's rows in `in_one_plane_rows`, `pose`, `apart`, `beside`,
`plane_differential`, `ellipse_pairs`, `ellipse_segment`, `rejections`, 1e-9).
- The cap: `PARTED_VISITS` cut from 4,096 to 16 (mutant 9) leaves every row green
  (`crates/geom-brep/src/curve_pair/plane.rs:106`). In my population 12 of 6,000 `f64`
  readings and 9 of 3,000 boxed ones then fall back to a refusal, so the number does
  work that no row sees.
- The new condition's size: `near` taken ten times larger (mutant 14) leaves every row
  green (`crates/geom-brep/src/curve_pair/beside.rs:314`).
  `legs_that_start_past_each_other_are_not_parted_by_a_line`
  (`in_one_plane_rows.rs:2754`) is one angle, `f64`, three values of the overlap.
- The far ends read first (`own_ends_clear`, `beside.rs:159`): skipped (mutant 2), every
  row green. It is not only "the cheaper thing to find": 2 of 3,000 pairs are then
  answered that the head refuses, both parting at 10.02 ε to 10.10 ε.
- "At `f64` the carriers' reading stands": with `f64` taking the corner's reading
  (mutant 8) every row is green, `a_slender_arc_far_out_crosses_its_chord_at_its_corners_alone`
  included (`crates/profile/tests/ellipse_segment.rs:540`), which the body lists for
  exactly that. Its assertion, `got.is_ok() || !matches!(got, Err(NonSimple))`, passes on
  any refusal.

The mutants that are caught: no `Joined` condition (1: 5 rows), its sign turned (11: 4
rows), a refusal's found meetings ignored (3: 1 row), the census's walk in place of the
lines (4: 14 rows and more), no unshared pair ever read (12: 3 rows), the whole reading
off (20: 7 rows).

**M5. The module doc names the reading that the code does not call.** BY-INSPECTION.
`crates/geom-brep/src/curve_pair/plane.rs:74` says the spans are read by
`[super::apart_past_ends]`, "by its line alone". The code calls `parted_past_ends`
(`plane.rs:490`), and `apart_past_ends` is the census's reading that goes on to the walk,
which the body says is the one not used here.

## NOTE

**N1. A refused pair now costs about ten times more, in a debug build.** DEMONSTRATED.
Twin ellipses side by side (`c2425`, `c7394`, `c7911` of my population, 1.37e-12), refused
before and after: 14 to 26 ms before, 139 to 153 ms at the head, `f64`, quiet machine. An
arc ending 0.5 ε above a line with its vertex 10.2 ε above (`h1`): 0.19 ms to 121 ms,
on a loaded machine.
Boxed: 0.5 s to 0.6 s. The body's figures are of an optimised build, which I did not
build, so its "33 ms at the worst" is neither confirmed nor contradicted.

**N2. A shallow corner's own crossing can stand far along the legs, and reads as the
corner.** DEMONSTRATED in 40 digits (`review/q9/exact_cross.py`). Lenses `c6017`
(1e-9), `c592`, `c7603` (1.37e-12): one arc's own ends are 0.36 ε to 2.2 ε off the
vertices, the legs leave at 5e-8 rad or so, and the two carriers change side once near
each vertex, between 7e4 ε and 7e5 ε, at 20 ε, and between 260 ε and 2,600 ε along. They
stay within 0.06 ε to 1.24 ε of each other until then, and the lenses are 765 ε to 3e8 ε
wide. The reader's new "clear" is the right topology. It is C5's reading of a corner, not
a second meeting.

**N3. Two newly clear pairs that I could not settle.** Both at 1.37e-12, 1 km out, with
an ellipse so slender (8,500:1 and 1,600:1) that my own construction of its phase from
the stored vertex is ill-conditioned, so I cannot say whose carrier is the right one.
`c574`, two ellipses sharing no vertex: clear at `f64`, both orders, and both thin boxes.
In 40 digits from the stored numbers they are 9.12 ε apart at their starts, under the
escalation, where the stored vertices are 10.9 ε apart. `c4402`, a corner, clear at the
±1e-3 ε box alone: past the corner the legs come to 9.78 ε of each other by my
construction. In neither does anything cross, and both stand far past the zero.

**N4. What the carriers answer, unchanged by this PR, that looked off.** DEMONSTRATED,
each the same with the PR's reading switched off (`Q9_MUTANT=20`).
- 24 of 9,000 pairs answer differently in the two orders at `f64`, among them a lens
  "clear, two vertices" one way and "two crossings, no vertex" the other (`c1352`,
  `c2022`, `c4995`, `c5457`, `c7201`, 1e-9, arcs 10.0 ε apart).
- 20 of 1,500 answer differently when turned, moved, mirrored or run backwards.
- Two lines whose corner ends are 0.9 ε past each other and that cross 90 ε on (`p1`,
  the PR's own example for `leave_apart`): the reader says clear, before and after. The
  new condition keeps the spans' reading from parting them; the carriers' reading had
  cleared them already.
- A span whose own end is 23 ε to 29 ε off its vertex refuses (`EndOff`) at `f64` and is
  read on at `Interval` (`c4402`, `c4111`).

**N5. Where the new readings lean on PR 11769's reading of a window.** BY-INSPECTION, and
one measurement.
- `closed_or_parted` asks the spans only where the refusal found no meeting off a vertex
  (`plane.rs:483`). Over a box that list is what the windows held, so a window read as
  holding nothing opens the question. The answer does not lean on it: `parted_past_ends`
  shows the spans apart everywhere by itself.
- `roots_from` reads its roots from the found meetings (`pose.rs:3036`). It makes boxed
  lanes give the clear that `f64` gave before the PR, including, in 5 of 3,000 pairs
  (`c1129`, `c1613`, `c1870`, `c2642`, `c2850`), an arc of nearly a whole turn whose far
  end comes back within 0.005 ε to 0.5 ε of the corner. That is the excuse of
  `a-meeting-does-not-say-how-far-its-stretch-runs`, now over a box as well.

**N6. `own_ends_clear` and `Joined` are stricter than the body says is needed.** See M4:
both refuse a few pairs at 10.02 ε to 10.1 ε that part. Sound, and at the band's edge.

**N7. The body's sentence on what is still refused is loose for one row of its table.**
"has a leg that ends in the band of the other leg" fits "never leave". Of "leave it, and
come back into it", the body's own reason is the far end too, and my oracle agrees for
those I looked at, but the row's name says only that the leg returns.

**N8. The brief names DESIGN's `[intrinsic.scale]`.** No clause has that id in
`docs/DESIGN.md` at the head (`git grep`). I read `[intrinsic.contingent]` and the other
`[intrinsic.*]` clauses.

**N9. My first oracle looked for a crossing only beside a corner.** The numbers in this
report are after I added a change-of-side check along the whole of both spans, refined by
halving, and re-judged every clear pair, every table and every loop with it
(`review/q9/geo.py`, `crossings`). It is blind where a carrier's radius is so large that
its rounding passes 10 ε (a 5,700 km arc at 1e-9), where I used 40 digits.

## The claims

1. **No false "clear": held.** My population (`gen.py`, seed 20261227): 9,000 pairs of
   lines, arcs and ellipses, corners at a drawn angle and aimed at the band, pairs
   sharing nothing (end on, twins, side by side), lenses, 30% of them 1 km out, a third
   at each ε, read at `f64` in both orders and at `Interval` of no width, ±1e-3 ε and
   ±0.3 ε. 1,455 readings are newly clear (74, 84, 121, 245, 931). The oracle flagged 6
   pairs; 40 digits cleared 4 (N2's three, and `c4111`, where my float check had read
   rounding as a crossing) and left 2 unsettled, neither of them a crossing (N3). No
   reading that the carriers gave is given otherwise (0 of 45,000).
2. **Refused for the PR's reason: held.** My seed's tables below; and of 217 simple
   closed loops at 1e-9, 216 validate, and one is refused at its junction's turn as before.
   A triangle with a short side I did not draw by itself.
3. **The cap: held.** By reading (`Unclear::Spent` to `NotShown` to `false` to
   `read.splice()`), and at 16 readings answers move only from clear to refused (21 of
   9,000). Slowest found: N1. No row holds the number (M4).
4. **`leave_apart`: held.** Right: without the condition (mutant 1) 10 of 6,000 `f64`
   readings become clear and my oracle faults 9. Enough: none of what is answered with it
   is wrong. Census: `apart_past_ends` on 7,034 of my pairs gives the same answer with
   the condition and without, in both directions (3,275 apart, 3,759 not);
   `parted_past_ends` moves from parted to not in 31, all but one of them lenses. `topo`'s
   own rows I did not build.
5. **The corner's root: held where exercised, with no row (M1).** 69 boxed readings
   answered by it, none wrong but N5's. With the roots swapped it answers nothing more
   than with it off, so no pairing of mine was the wrong way round. At `f64` it moves
   nothing in 6,000 readings (mutants 5 to 8). The naming of an angle a turn off was not
   exercised by any pair of mine: not settled.
6. **Smooth joints: held for what validates, broken for the wording (M2).** 250 loops a
   tolerance (`gen_loops.py`, seed 31): an ellipse arc into a line, an arc or an ellipse
   arc, of equal bend, a hair off and well off, the same way and folded back, closed by a
   ring of lines. Newly validating: 76, 40 and 74 at 1e-9, 1e-6 and 1.37e-12, every one
   simple by a change-of-side check of every pair of its segments. Crossing loops: 33, 17
   and 33, none validates. None was extruded or revolved.
7. **Order, frame, reversal: held.** No new order dependence (0 of 9,000; N4 is the
   carriers'). 1,500 pairs in six poses: 3 at `f64` and 1 boxed differ through a new
   answer, each clear in some poses and refused in others, all at 1.37e-12 and the band's
   edge. In one of them (`c565`, a lens) the new clear in one pose stands beside the
   carriers' own "meeting" in another; the carriers already said clear in a third.
8. **No rounding pad, metres only: held, by reading.** The new source has two literals
   (`2.0` in `near`, and the quadratic's half). `shown` and `positive` prove a sign with
   no band. `named_in` compares enclosures' ends to choose a name, and decides nothing.
9. **`Dual` and `Sym<Interval>`: answers held on 77 loops, derivatives not settled.**
   `f64`, `Interval`, `Dual64` and `Sym<Interval>` give the same answer on each of the
   first 77 loops at 1e-9 (the run was slow and I stopped it there). I ran no derivative.
10. **The tests can go red: broken in part.** M1 and M4.
11. **The tables: held.** Seed 9, 40,000 a source, `f64`, before and after:

    | the two legs | 1e-6 | 1e-9 | 1.37e-12 |
    |---|---|---|---|
    | never leave | 1,256, 1,256 | 1,467, 1,467 | 845, 845 |
    | leave and come back | 121, 121 | 260, 260 | 8, 8 |
    | leave for good | 93, 13 | 1, 1 | 0, 0 |
    | no vertex shared: now answered, still refused | 181, 42 | 142, 15 | 108, 9 |

    The 13 and the 1 left read 10.0003 ε to 10.0184 ε by my sampling. Those sharing no
    vertex are at 10.00 ε, two under it. Newly clear in all: 1,141, 744 and 745, none
    wrong. Only refusals moved. My corners are the row's `joint` and `legs` in turn, so
    the mixture is not the body's.

## Spec deviations

Reported by the PR: the fold whose legs lean apart by less than they bend; the joint of
about 100 ε in radius; the boxed shallow corner, which has a row.

Not reported:
- The spec row says `a_boxed_corner_of_a_short_line_is_the_corner_alone` holds
  `roots_from`. It does not (M1).
- The row and the body say what is left of the smooth-joint refusal is the fold. Loops
  whose curves cross again get it too (M2).
- The joint of about 100 ε has no open row: its row,
  `a-smooth-joint-whose-two-bends-agree-is-refused-with-an-ellipse-arc`, is closed here.
- Six links to the closed row (M3).

## Rubric

- **Idiom and structure: 4.** The new reading is small, sits behind one gate and reuses
  the census's parts; the refusal-to-answer literal and the vertex predicate are each
  written again (S3, S4).
- **Test quality: 3.** `what_the_spans_answer_parts_for_good` and the differential's
  rows are good and catch six of my mutants; one of the four changes has no row, and the
  cap, the threshold and the `f64` rule have none either.
- **Honesty of docs and comments: 3.** The body's tables hold and its "Not won" list is
  candid; a "Red where" that is no longer true, a module doc naming the wrong function,
  six stale links, and a sentence on the wording that is wider than the code.

## Style

Questions exercised: Q1 (both searches, prose and data), Q2 (the pattern, and the
comments on the new code), Q3 (each new row's assertions, and by mutants), Q4 (who cites
the closed rows), Q5 (module docs of `plane.rs` and `beside.rs` against the code), Q6
(the three "Not won" items and the measured figures), Q7, Q8 (the whole of `beside.rs`
and `plane.rs`, and `validate.rs` around the wording). Q2's `git blame` I did not run:
the clone is blobless.

Those that matter most: S1, S2, S5, S9.

- **S1 (Q3, sure).** `crates/geom-brep/src/curve_pair/in_one_plane_rows.rs:1909`. The
  row's "Red … where the roots are read from the carriers alone" was true when it was
  written and stopped being true later in the same PR. The class is a "Red where" note
  that a later commit of the branch falsifies; I would look at every such note on a row
  that asserts a pair is "its vertices alone", since the spans' reading now answers many
  of those by another road.
- **S2 (Q3, sure).** `crates/profile/tests/ellipse_segment.rs:550`.
  `got.is_ok() || !matches!(got, Err(NonSimple))`: the first half is implied by the
  second, and any refusal passes. The row is listed in the body as holding a false
  crossing at `f64`, and my mutant of that rule leaves it green.
- **S3 (Q1, sure).** `crates/geom-brep/src/curve_pair/plane.rs:496` and
  `crates/profile/src/meeting.rs:146`. The same literal turns a refusal into `Meetings`
  (`shared`, `found` as `points`, `beside`, `undecided: None`, `took_in` empty) in both.
  One is the reader and one is its caller, so the second may now be reached less, or
  never.
- **S4 (Q1, sure).** "A meeting at a vertex that the two share" is spelled at
  `plane.rs:479` (`at_vertex`), `crates/profile/src/meeting.rs:160`
  (`at_shared_vertex`), `in_one_plane_rows.rs:1539` (`only_vertices`) and
  `crates/profile/src/plane_differential.rs:552` (`at_the_vertex`). Four closures over
  `(Hit::End, Hit::End)`; the PR adds the first.
- **S5 (Q5, sure).** `plane.rs:74` names `apart_past_ends` for what `parted_past_ends`
  does (M5). The neighbouring sentence "So it changes no answer" reads oddly beside a
  change whose point is to turn refusals into answers.
- **S6 (Q1, likely).** `crates/geom-brep/src/curve_pair/beside.rs:661` (`shown`),
  `pose.rs:4790` (`positive`) and `plane.rs:573` each prove one margin's sign with no
  band and map the result to a bool. Three small spellings of one thing, two of them
  new.
- **S7 (Q2, sure).** `plane.rs:100`. The comment on `PARTED_VISITS` rests on two
  measurements (one pair in 250,000 at 1,024; 30 ms) and nothing takes them again. Its
  last clause, "and a millisecond at most of them", I could not parse.
- **S8 (Q6, sure).** The body's cost figures (99 in 100 within 1 ms and 5 ms, 33 ms at
  the worst) have no register in `ci.yml` or `nightly.yml`, and the cap has no row (M4).
  A number that the code computes with.
- **S9 (Q6, sure).** The joint of about 100 ε is disclosed as not won and has no open
  row. The fold is named in two open rows. "Deferred" with its row closed is no
  schedule.
- **S10 (Q4, sure).** The six links of M3. The class is a link to a row by path from
  code: `work.py lint` passes with them, so nothing notices when the row closes. I would
  look for the same after any row is closed with a residue moved to a new row.
- **S11 (Q7, unsure).** `plane.rs:475` to `:503`. `closed_or_parted` seals a reading,
  looks at it, drops its record under F84 and builds an answer from what it saw. That is
  the shape that `Sealed`'s own doc warns about. I think it is right here, since what it
  copies are vertices, but it is the only F84 site I saw that uses what it dropped.
- **S12 (Q7, likely).** `beside.rs:305` to `:315`. `runs` calls `far()` twice, once
  inside `any_past` and once for `near`, and takes `over` from outside with the same
  sign for both legs. The sign is right (I checked it), but it reads as an oversight
  until one works it out.
- **S13 (Q2, likely).** `beside.rs:142`. "An end that is not shared is read first … the
  cheaper thing to find" presents `own_ends_clear` as a shortcut. It changes answers
  (M4).
- **S14 (Q3, likely).** `in_one_plane_rows.rs:2672`. `what_the_spans_answer_parts_for_good`
  draws lines and circles only, at the file's fixed band of 1e-12, so no ellipse reaches
  the nets through a row, and the tolerance of the run does not reach it.
- **S15 (Q3, likely).** `in_one_plane_rows.rs:2754`. `parted_past_ends` is called with
  256 readings there and with 4,096 in the reader. The row would not see a change to
  either.
- **S16 (Q8, unsure).** `crates/profile/src/validate.rs:308`. The ending is chosen by
  one flag set far away (`:2201`) for any tangent joint. Each PR has given it one more
  case to speak for; the text now has to be true of a fold, a joint of small radius and
  a pair undecided for something else (M2).
- **S17 (Q5, unsure).** The PR body's first paragraph: "No answer it gave before the
  spans were read has moved". True at `f64` and of the spans' reading. Over a box
  `roots_from` moves refusals to answers inside the carriers' own reading, which the
  sentence does not cover and the next section says.

## What I executed

- Built `geom-brep`'s lib tests and `profile`'s lib and `tests/all`, debug, with my
  probes and an environment switch of 14 mutants (`Q9_MUTANT`; unset is the PR).
- At the head: `curve_pair::` whole and `profile` whole at 1e-9; the PR's row sets at
  1e-6 and 1.37e-12 (107, 11 and 106 pass at each).
- The population, in five lanes; a slice of 3,000 under mutants 1, 2, 5 to 9 and 14; the
  census's reading on 7,034 with and without the new condition; 1,500 pairs in six
  poses; hand cases of an end held off its carrier.
- The differential's three sources at seed 9, 40,000 each, three tolerances, before and
  after.
- 250 loops a tolerance through `Profile::validate` at `f64`, before and after; 77 of
  them in four scalars.
- 13 mutants against the PR's rows at 1e-9; mutant 5 against all of `curve_pair` and all
  of `profile`; both readings off (25) against `in_one_plane_rows`.

## What I did not

- No optimised build, so no cost figure of the body's is checked.
- `topo`, `sweep` and the rest were not built: no census row, no extrude or revolve.
- No derivative was read. `Sym<Interval>` and `Dual64` saw 77 loops and no pair of the
  population.
- Mutants ran at 1e-9 only.
- No clippy, fmt, gates or `work.py lint`.

Cut short by the machine: the container restarted once and took the first run of the
population with it; builds waited up to 25 minutes for a slot; one mutant run of 45
minutes wrote nowhere through a mistake of mine in its path and was run again.
