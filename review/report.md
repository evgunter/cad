# Review of PR 11769: a span's end is on its own span by its name

Frozen head `fa42f40839dff56bfd9c2efeff3cbc2dfbf2aabd`, merge-base
`3d0747f69d258d77868bc8dc7e1f86f40f0f69a2`. ε is 1e-9 unless said. "Clean" means that
the bracket holds no escalation.

## Verdict

**NOT-MERGEABLE-AS-IS**: 1 MAJOR, 2 MINOR, 7 NOTE.

The change does what its code says, and no answer at a point scalar moved in 270,000
readings. But over a box it lets a wrong answer through with nothing open, and a drawn row
of `geom-brep`'s own suite now goes red in about half of its draws. The wrong answer's
cause is older than the PR and one word long, as far as I can tell.

## MAJOR

**J1. `meet` answers "no meeting" with nothing open where every member crosses, and
`a_box_with_nothing_open_records_as_its_members_by_either_way` goes red for it.**
DEMONSTRATED. The wrong answer comes from
`crates/geom-brep/src/curve_pair/pose/window.rs:635`, which the PR does not touch. The end's
reading against itself was open beside it at plain `Interval`, and
`curve_pair.rs:1533-1554` removes that reading.

*The row.* It is in the `ci` suite, draws a fresh seed each run, and asks what this PR
promises: a box with nothing open answers as each member. I ran the unmutated head and the
base at the same seeds (`CAD_FUZZ_SEED`), ε 1e-9:

| seeds | base red | head red |
|---|---|---|
| 1001 to 1020 | 0 | 10 |
| `0x3ed9e6acafa8fd19`, `0xc996d91a43b7d02a` (met by chance under two mutants) | 0 | 2 |

Red at the head: 1002, 1003, 1005, 1007, 1009, 1013, 1017, 1018, 1019 and 1020.
The body's green run of `geom-brep`, and one of mine, drew a lucky seed. The row calls one red known and rare, a member open on `EndRunRead::Run`; none
of these is that.

*Seed 1005.* Two circles of radius 0.2506 and 20.24, the first moved by ±4.58e-7. The box
reads both ways: no meeting, nothing open. All five members read, both ways: one crossing,
nothing open. The box's record holds `MeetRead::Meets: Negative` where each member's holds
`Zero`. At 1007 the middle does the same. At 1002, 1003, 1009, 1013, 1017, 1018, 1020 and
`0xc996…` members refuse where the box is closed.

*By hand.* `a`: the unit circle about `(0, d, 0)` in the plane z = 0, over [−len, len].
`b`: the unit circle about (2, 0, 0) in the plane y = 0, over [π − 1, π + 1]. They cross at
(1, 0, 0) at d = 0, inside both spans. Both orders say the same:

| scalar, len | half width of `d` | base | head |
|---|---|---|---|
| `Interval`, 0.1 | 0.02, 0.05 | no meeting, two `SpanRead::On` open | no meeting, **clean** |
| `Interval`, 0.01 | 0.02, 0.05 | no meeting, two `On` open | no meeting, `EndChord` open |
| `Sym<Interval>`, 0.003 and 0.01 | 0.01 to 0.15 | no meeting, **clean** | the same |
| `Sym<Interval>`, 0.03 | 0.03 to 0.15 | not run | no meeting, **clean** |
| `Sym<Interval>`, 0.1 | 0.1, 0.15 | not run | no meeting, **clean** |

So at `Sym<Interval>`, the drive's scalar, **the fault is there at the merge-base**, and this PR
neither causes nor worsens it for this pair. It wants a row of high priority whatever
becomes of the PR. At plain `Interval` the PR is what makes it clean.

*Cause.* `holds_only` lists the turns of a window that reach the span with
`while positive(PairWindowRead::Width, t1 - (at - reach))`, and `positive` is `false` on an
undecided reading. Where that reading is undecided the list comes out empty, nothing is
read, and the window is said to hold no meeting. `reaches` (not decided empty), which the
next reading uses, is the direction that this one needs. With `reaches` at line 635, in a
scratch tree at the head: seeds 1002, 1003, 1005 and `0xc996…` are green, and every
`Interval` line of the hand-made pair refuses on `EdgePairPose::Basin`. I ran no other row
with it, and did not try it at `Sym<Interval>`.

**Seed `0x3ed9…` stays red with it**: the box is closed, and all five members answer alike
but leave `PairWindowRead::On` open. That is another kind, near the filed
`a-member-can-leave-an-ends-run-open-in-a-box-that-closes` and not the reading it names. Its
cause is not found.

*Reach.* `Coplanarity::Given` pairs never enter this code, so `profile` is not reached.
`crates/sweep/src/loft/stacking.rs:606` (`arc_pair_meets`), `crates/topo/src/screw_turns.rs:257`,
`crates/topo/src/splitting/section_loops.rs:449` and `crates/topo/src/face_boundary.rs:67`
read `Ok` with no point as clear. BY-INSPECTION: I drove none of them into it.

*In the body*, "No answer was wrong" is not so: at the base this pair's answer was wrong
over a box, with a reading open beside it at `Interval`.

## MINOR

**m1. The body's first paragraph claims an effect that the drive already had.**
DEMONSTRATED for the row's own pair. The body says that such a sketch "can now be
certified over the box". The drive replays every leaf at `Sym<Interval>`
(`crates/editor-core/src/drive.rs:247`). I put the pair of
`an_ellipse_arcs_pair_leaves_one_answer` through `judge_pair` at that scalar, with `x`
one parameter, **at the merge-base**: clear with nothing open at half widths 1e-6, 1e-3
and 0.1. I take the cause to be that an end's
distance from itself is one expression less itself there; I did not trace it. Level lines of
2.5 m (the same three widths) and 0.05 m (1e-6 and 1e-3) say the same. Only plain `Interval` left the reading open.

So the gain that I can show is at plain `Interval`. It may also reach the drive where a
value is carried as opaque; I did not find such a case and the PR names none. The row's
"What it costs" makes the same claim
(`work/ovoid/a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open.md`), and its P1
rests on it. The new `a-boxed-crossing-…` row says that the crossing is undecided at 1e-6:
true at `Interval`, but at `Sym<Interval>` it reads the crossing at ±1e-6, and is
undecided at ±1e-3 and ±0.1. Neither row names its scalar.

**m2. "An undecided chord stays on the record" is pinned by no row.** DEMONSTRATED for
`curve_pair::`. `crates/geom-brep/src/curve_pair/span.rs:2189`. With that one reading made in
`k_stats::detached` and its record dropped, 687 of the 688 `curve_pair::` rows pass, and the
one red is J1's row, at a seed that is red at the head with no mutant. This reading is the only
thing that tells a caller that the box holds members whose end has the other name (claim 4).
The body's third mutant is another one: it makes the stop the start.

## NOTE

**N1. The changed expectation is right, and its words are not.** DEMONSTRATED.
`end_rule_rows.rs:258`: "The two meet at the line's end alone there, as at every member";
the body: "It still joins no run". The answer over 1.2..12 is one point kept as the arc's
start on the line's inside, with the pair of ends **taken in** along a run; line first,
the kept point is the end pair, and the start is taken in. So a run joined. All 41
members that I read say the same names and the same taken-in place. What is still false is
the row's direct call of `run_joins`. The row checks neither names nor `took_in`.

**N2. The verdict log moved in 99.3% of readings at f64, and the body does not say so.**
DEMONSTRATED. 49,656, 49,622 and 49,658 of 50,000 at ε 1e-9, 1e-6 and 1.37e-12. A start
logs no verdict on its own span; a stop logs `EndChord` where it logged its own reading.
No escalation and no answer moved. Whoever compares logs will see it.

**N3. A short line still leaves a reading open.** DEMONSTRATED at `Interval` through
`meet`. A level line at (3 ± w, 0.5) of length 0.05 at w = 0.1, and of 1e-3 at w = 1e-3,
1e-2 and 0.1, clear of the arc by about a metre, answers clear with `EndChord` open, in
both orders. `read_end` asks `own_end` even where the other span is read off
(`curve_pair.rs:1547-1551`), when no meeting needs a name. Not a regression. The body's
headline has no such limit. In `profile`, a 0.05 m line boxed by 0.1 does not build at
`Interval`, so this may not be reachable there.

**N4. Over a box about the zero, one name is given with the reading open.** DEMONSTRATED.
Chord 0.8 to 2.3 ε, the line about 1.05 to 1.6 ε below: the box says `Stop` with `EndChord` open,
and the member at the low end says `Start`. One meeting each way. That is what the doc
says, but topo's `meet_unlogged` (`crates/topo/src/census/curved.rs`) drops escalations
when `meet` answers, so that reader does not see it. BY-INSPECTION for the reader.

**N5. The boxed crossing's row says "That decides that the two spans cross", and it does
not.** BY-INSPECTION, by arithmetic.
`work/ovoid/a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes.md`.
Take the *lower* half of the same ellipse and the same line from (0.5, 0.5) to (0.5, 3).
The arc's ends are still (2, 0) and (−2, 0), right and left of the line, and the line's
ends still lie inside and outside the ellipse. All four signs are the same, and the spans
do not meet: the line leaves the ellipse at y = 0.968 and the arc crosses the line at
y = −0.968. The row's second open point (both separate at one root) is therefore the proof
itself and not a detail left over.

**N6. The proposal "charging nothing" still reads signed distances of ends**, which are
rounded at a point scalar, and an end within the band of the other curve leaves its sign
open. The row's list of what is not worked out has neither. BY-INSPECTION.

**N7. The seven-row and one-row counts in the first work row are of a scratch tree at an
older base**, and are left standing. BY-INSPECTION; I did not repeat them.

## The claims

1. **No answer moved at f64: held; "record" only in part.** 25,000 pairs in both orders at
   each ε, seed 7, then 20,000 pairs in both orders at f64 and 20,000 lines at `Dual64` at
   each, seed 21. Points bit for bit, names, order, kinds and open readings are the same in
   all. Verdict logs moved: N2.
2. **Every member: broken (J1).** My own draw was kinder than the suite's, which draws pairs
   nearly in one plane. 6,000 pairs in both orders at each ε over boxes, 24 members each. No
   refusal that became an answer was contradicted by a member; pair 496 (seed 21) is J1 again.
   The other clean differences
   were read and are of these kinds: `shared` named by a member where the box names none,
   with the same point; and a run's ends listed over the box and not at the member. I take
   both as benign. `Dual64` is under claim 1. `Sym<Interval>`: 75 pairs in both orders, no
   contradiction, and then J1's table.
3. **Held** at 41 members. N1 for the words.
4. **Held as documented.** N4 for who sees it. I found no pair that two ends turned into
   two meetings, or two into one, that a member contradicts with nothing open.
5. **Broken (J1).** The end's own reading was the only thing open beside a wrong answer of
   the pose, and the suite's drawn row leaned on that.
6. **Held.** Random pairs with named vertices matched at f64. Mutants that name by the
   first span only, or that leave out only the first span's, are red.
7. **Held, BY-INSPECTION.** No file of the walk is in the diff, and `meet` sends walked
   pairs away before `closed`.
8. **Not settled.** What the gap backs matches the code and the two rows it names. The
   proposal is N5 and N6. The scalar is m1.
9. **Held but for m2**, and J1 for the row that goes red without a mutant. Table below.

## Mutants

| mutant (`review/probes/mutants.py`) | rows |
|---|---|
| `vert_first_only`: a vertex named by the first span's end for both | red, 1 (`an_end_of_each_that_is_one_vertex_is_a_meeting_unread`) |
| `vert_never`: the second span's named ends are read | red, 1, and J1's row |
| `swap_names_second`: the second span's names exchanged | red, 16 |
| `refusal_as_off`: a refused end read as off | red, 12 |
| `second_first`: the second span's ends offered first | red, 1 (the new parameter row) |
| `chord_off_record`: the undecided chord dropped from the record | **green**, 345; over all 688 only J1's row, red without it too (m2) |
| `chord_off_carrier`: the chord evaluated at the parameters and not at the stored ends | green, 345; I know no input that tells the two apart |
| `asked_only_where_on`: `own_end` asked only where the other span is on | green, 345; no defect, and a way to close N3 |

## Spec deviations

- Reported by the PR: the one changed expectation; the crossing left out and filed. Both
  are fair.
- Not reported: the verdict log's move (N2); the first row's "Done when" was narrowed in
  the same PR that closes it, by moving the crossing to the new row. That split is
  disclosed in the body, the edit of the criterion is not.

## Rubric

- **Idiom and structure: 4.** The end's name is a field and not a convention, and the two
  loops of `end_candidates` became one. The name is dropped again by `feet` for the pose.
- **Test quality: 3.** The parameter row and the zero row are sharp and go red. The changed
  row pins a count and not the names, and m2 is unpinned.
- **Honesty of docs and comments: 3.** Deviations are mostly disclosed, but the headline
  (m1), "No answer was wrong" (J1) and "joins no run" (N1) do not match what I measured.

## Style

Questions exercised: Q1 to Q5, and Q7. The one that matters most is S1.

- **S1. The module's first bullet still says that every candidate that names a point is
  settled "by `Span::contact` on both spans"** (`crates/geom-brep/src/curve_pair.rs:5-8`). An end is now the case that is not.
  `pose.rs:885` and `:1365` were updated and this one was missed. Q4, Q5. Look at the other
  "read on both spans" lines in these two files. `sure`
- **S2. `a_candidate_with_no_window_reads_as_its_point_alone` still drives ends through
  `Found::read`** (`meet_rows.rs:2628-2660`), a road that no caller takes for an end any
  more, while its doc now says "Witnesses and exact roots state no window, so this is their
  read". Its inputs are only ends. `read_end` has no such row. Q3, Q4. `sure`
- **S3. The rule that a point at both ends is the start is held twice in `span.rs`**, in
  `own_end` (2186) and in the end reading behind `read` (about 1448 and 1904), and tied by
  a sentence. A change to one leaves the other. Q1, Q2. `likely`
- **S4. `EndCandidate` holds a `bool` for which span and a `Candidate` whose `ta` and `tb`
  the same `bool` tells apart**, so `end_candidates`, `read_end` and the new row each
  branch on it to say "own" and "other". Q7. `unsure`
- **S5. `end_rule_rows.rs:297` keeps the message "left open"** for a line that now asserts
  a meeting. Q4. `likely`
- **S6. The profile row's widths are at `Interval` alone**, and the scalar that the drive
  uses is in no row about this pair (m1). Q3. `sure`

## What I executed

- `probe_f64`, `probe_box`, `probe_sym` and the hand-made rows in
  `review/probes/rev_probe.rs`, built into `geom-brep` at the head and at the base.
- `review/probes/rev_probe.rs` goes beside `curve_pair.rs`'s other modules, with
  `#[cfg(test)] mod rev_probe;`. `mutants.py` applies a mutant, and `an2.py` compares two box dumps.
- `review/probes/profile_probe.patch`, on `profile` at both. Its last cases stop at a line
  that does not build at `Interval`; the lines before are what m1 cites.
- `geom-brep`'s `curve_pair::` rows at the head: 688 passed, none failed, at the seed drawn.
- The drawn row at the seeds above, at the head, at the base and with line 635 changed
  (`review/probes/fuzz_seeds.sh`).
- The mutants, over `end_rule_rows in_one_plane_rows either_way_rows own_meeting_rows
  joint_rows seam_rows one_curve_rows two_line_rows curve_pair::meet_rows spans_apart_rows
  found_meeting_rows ladder_rows` (345 rows); `vert_first_only` and
  `chord_off_record` over all 688.

**Not executed:** the `topo`, `sweep`, `editor-core` and full `geom-brep` and `profile`
suites, clippy and the gates; the body's four mutants; any caller of `meet` driven into J1;
the suite with the change at `window.rs:635`. `probe_sym` was stopped at 75 pairs, being
slow on a shared machine.
