# Review of PR 11769: "geom-brep: a span's end is on its own span by its name"

Frozen head `fa42f40839dff56bfd9c2efeff3cbc2dfbf2aabd`, merge-base
`3d0747f69d258d77868bc8dc7e1f86f40f0f69a2`. The PR's body was read again
before this was written and its head had not moved.

## Verdict

**APPROVE-WITH-FIXES.**

No MAJOR. The change does what it says where it matters: over 240,000
`f64` readings no answer moved against the base, over boxes no answer the
head newly gives was contradicted by a member with nothing open, and the
changed expectation is every member's answer. The fixes asked for are in
what the PR says of itself and in what its rows pin: one sentence of the
body is false in its letter (claim 1, "record"), the changed row's comment
is true of one order only, two doc comments now state a premise the change
removed, and "an undecided chord stays on the record" is pinned by no row
that I ran (a mutant that drops it passes the whole of `geom-brep`'s ci
suite and of `profile`'s).

Counts: **0 MAJOR, 5 MINOR, 7 NOTE, 17 style findings.**

## MAJOR

None.

## MINOR

**m1. The verdict record moved at `f64` in nearly every pair; the body does
not say so.** DEMONSTRATED.
`crates/geom-brep/src/curve_pair.rs:1548`, `:1550`;
`crates/geom-brep/src/curve_pair/span.rs:2186`.
Input: 40,000 random pairs (lines, circles, ellipses; an end of one 0 to
20 ε from the other; chords 0 to 20 ε), each in both orders, at each of ε
1e-6, 1e-9 and 1.37e-12, read by a binary of the base and by the head.
The answers (their whole `Debug`), the escalations and the order of the
meetings were identical in all 240,000. The list of verdicts differed in
79,922 of the 80,000 readings at 1e-9 (the other two ε I compared on
answers and escalations, and did not count the lists): the
head no longer records `SpanRead::On` Zero and `SpanRead::At` of an end on
its own span (about 305,000 and 305,000 fewer), and records a bare
`SpanRead::EndChord` for each stop (about 139,000 more, 7,200 of them
Zero). The head's list is not a subsequence of the base's. Nothing I ran
goes wrong by it, and it is what the change is. But a reader of the brief's
claim 1 ("no answer, end name, order or record moved") or of the body's "No
answer was wrong" would not learn that every pair's verdict vector changed,
and DESIGN `[verdicts.consumers]` has readers of that vector
(`crates/topo/src/census/curved.rs:800` keeps it off the log for that
reason; `crates/profile`'s rows compare it between lanes). It belongs in
the body, with which doors log it.

**m2. "An undecided chord stays on the record" is pinned by nothing I
ran.** DEMONSTRATED (mutant `quiet`, `review/mutants/apply.py`).
`crates/geom-brep/src/curve_pair/span.rs:2189`;
`crates/geom-brep/src/curve_pair/end_rule_rows.rs:305`.
The mutant reads the chord and drops its escalation
(`k_stats::detached` then `k_stats::supersede`). The whole of
`geom-brep`'s ci suite and the whole of `profile`'s pass with it. The new
row `a_stop_is_the_start_only_within_the_zero_of_it` has a chord in the
gap (3 zeros, under the escalation of 10) and asserts only the name
`Stop`; it opens no bracket. So the one sentence of the change that
carries its honesty over a box ("the stop is named, and the record says
that it might be the start") can be deleted with every row green.

**m3. The name on an undecided chord is taken as decided by any reader
that drops an answered meeting's record, and the head gives a few such
answers that the base flagged.** DEMONSTRATED, the class pre-existing.
`crates/geom-brep/src/curve_pair/span.rs:2190`;
`crates/topo/src/census/curved.rs:859`.
Input (`review/dropped.py`; population 7 of the probe, two spans of one
circle, the first all but closed with a boxed chord): case 4548 at ε 1e-9
and 1.37e-12, case 916 at 1e-9, six readings. The base answered two
meetings **with `undecided` set**; the head answers three with `undecided`
clear and `SpanRead::EndChord` open, naming the first span's side `(E, E)`
where 7 of the 77 members sampled name `(S, E)`. `meet` is `Ok`, so
`meet_unlogged_past` (a `Whole` asker included, since `met.undecided` is
`None`) drops the escalation, and what is left says `Stop` with nothing
beside it. The same shape with the base's answer unchanged occurs 248
times in those runs, so the convention is not new; what is new is that the
flag the base raised (for another reason, the end read on itself) is gone
in these. The body's claim 4 holds as written ("stays on the record"), and
the answer to the brief's question "does a reader that uses the meeting see
it" is: one that keeps the record does, `topo`'s census door does not.

**m4. The changed row's comment is true of one order.** DEMONSTRATED
(`c6_claim3_printed`).
`crates/geom-brep/src/curve_pair/end_rule_rows.rs:258`.
"The two meet at the line's end alone there, as at every member." For the
box 1.2 to 12 escalations: `meet(arc, line)` lists one meeting `(Start,
On, AtEnd)`, the arc's far start, strictly inside the line, with the
line's end in `took_in`; `meet(line, arc)` lists `(Stop, Stop, AtEnd)`,
the line's end, with the other in `took_in`. All nine members sampled
across the box give the same two shapes, so the expectation `[Some(1); 2]`
is right; the sentence is not, for the first order. The row counts points
and so cannot tell.

**m5. The row's new answer is not a clean one, and neither the row nor the
body says so.** DEMONSTRATED (same probe).
`crates/geom-brep/src/curve_pair/end_rule_rows.rs:298`.
Over that box the head's answer leaves `MeetRead::OverGap` open in both
orders; every member leaves nothing open. The body's "was refused, and is
now one meeting in either order" reads as decided. It is decided for a
reader that drops the record and undecided for one that keeps it, the same
split as m3, in a row whose name is about a comparison left open.

## NOTE

**n1. Over a box the new answers arrive only where the other span's
reading does not wrap.** DEMONSTRATED. Random frames, 1,500 pairs with an
end sliding along the other span: 44 answers the base refused, all for
boxes under about 3 ε. Axis-aligned frames: 3,355 new clean answers and
1,201 new with a reading open at 1e-9, 2,512 and 772 at 1e-6. The body's
"at every width above about ε" describes the fault; a reader may take it
for the reach of the fix, which is narrower in a general frame.

**n2. Two spans of one line, reversed, over wide boxes: the box lists the
ends and every member lists the run alone, both clean.** DEMONSTRATED,
pre-existing in kind. Cases 3741 and 3744 at ε 1e-6 (population 6): head
`met 3 run=true` with two end meetings, nothing open; every member `met 1
run=true (On, On, Along)`. The base refused these two and gave the same
kind of answer in 16 others, so the box and member differ in how a shared
run is listed (pose `Coincident` against `Run`), and the head reaches it
in more inputs. I count it no contradiction: both say one shared run.

**n3. The chord is read whether or not the end is on the other span.**
DEMONSTRATED. `crates/geom-brep/src/curve_pair.rs:1548`, `:1550`: `both`
takes `own_end`'s value as an argument, so an arc whose two ends are in
the gap of each other leaves `SpanRead::EndChord` open on a pair that
meets nowhere (1,380 of 80,000 `f64` readings answered "no meeting" with
that escalation, the same at the base, which read it through
`Span::contact`). A mutant that asks the chord only where the other span
holds the end (`lazy`) passes every row I ran. So nothing pins either
behaviour.

**n4. The walk has the same fault and no row.** BY-INSPECTION.
`crates/geom-brep/src/curve_pair/walk.rs:1775`, `:1777`: `read_both((a,
&[t]), (b, &feet), q, band)` reads a spline span's end on its own span.
The body says the walk "has its own reading of ends and is untouched",
which is true; it does not say that its reading is the one this PR calls
the fault. I found no tracker row for it (`work/cpair/` has rows on the
walk's window and on a run's length over a box, none on an end read on
itself).

**n5. The spec's Done-when is narrowed.** BY-INSPECTION, reported by the
PR. The row asked for the boxed pair certified; the PR certifies the pair
that is clear and files the crossing. That is declared in the body and in
the row. It leaves `an_ellipse_arcs_pair_leaves_one_answer` saying *Not
yet* with a link, as CLAUDE.md asks.

**n6. A line that clears the arc by less than its box is wide is still
undecided.** DEMONSTRATED (`c6_the_rows_input_printed`,
`crates/profile/src/validate.rs`): `x = 2 ± 0.1` and `1.999 ± 0.1` read
`MeetingUndecided` while every member validates; `2.5 ± 0.1` and `3 ± 0.1`
validate. This is the enclosure's width and no defect, and the body's
example ("clears by a metre") is honest about it; the row's widths (0 to
0.1 about 3) do not come near it.

**n7. The filed row's input table is as stated at the level I could
see.** DEMONSTRATED in part. `x = 0.5`: `NonSimple … Crossing` at half
widths 0 and 1e-12, `MeetingUndecided` at 1e-8, 1e-6, 1e-3 and 0.1, every
member a crossing. My probe saw `profile::Gate::SegmentsMeet` open at the
profile's door and did not print the inner predicate, so "on
`MeetRead::PairGap`" I only read (`Found::read_placed`).

## The nine claims

1. **At `f64` no answer, end name, order or record moved.** *Answers, end
   names, order, escalations: held. Record: broken in the letter (m1).*
   Ran: 40,000 pairs × 2 orders × 3 ε against a binary built from the
   base's `curve_pair` sources; a second run of 6,000 at the `Dual` lane
   (head equal to base, and equal to its `f64` member). The base's reading
   was then put behind a switch in the head's source (`C6_BASE`) and its
   output checked byte-identical to the base binary's (110 MB), so later
   runs compare within one binary.
2. **Over `Interval`, `Dual`, `Sym` every answer holds at every member.**
   *Held as far as tested; `Sym` thinly.* Ran, `Interval`: each box
   answer against 77 members (centre, 64 corners, 12 random). General
   population 3,000 pairs: no new answer, 493 open lists shorter, 2 moved
   answers both to the members' name. Slides and axis-aligned populations
   at three ε, about 26,000 pairs: about 15,400 answers the base refused,
   **none with nothing open that a member answers otherwise, none a member
   refuses** (other than n2's listing difference). Disagreements all carry
   an open reading or `undecided` (m3 is the residue). `Dual`: 6,000, no
   difference. `Sym<Interval>`: 549 readings in two populations, no
   difference between base and head and none in what is left open; the
   lane is slow (about 0.5 s a reading) and I did not check its answers
   against members.
3. **The changed expectation is right.** *Held; its comment and its
   cleanliness are m4 and m5.* Ran: the row's input printed at the base
   and the head, both orders, with nine members across the box, and for
   boxes 1.01 to 400, 0.2 to 0.9 and 0.9 to 1.2 escalations. No end names
   were exchanged. Below the escalation the head equals the base; astride
   it both refuse.
4. **The stop is the start only where the chord reads zero; undecided
   stays on the record.** *Held; whether a reader sees it is m3, and no
   row holds it is m2.* Ran: the populations above with chords 0 to 20 ε
   (the head names what the base named in all 240,000 `f64` readings);
   population 5 over boxes, 17,542 readings, where the box's name differs
   from a member's only with `EndChord` open. *Two meetings where there is
   one*: none found. The ring holds the second end where the chord is under
   the escalation, and a chord box astride it refuses; in the same-carrier
   populations every answer with more meetings than a member's had a
   reading open or was n2.
5. **No reader leans on what the end's own reading used to refuse.** *Not
   broken; two doc premises are stale (s3, s4).* Read:
   `one_meeting_holds_one_end`, `joined_to_ends`, `stretches`, `finish`,
   `keep`, and the callers outside the module (`topo` census, booleans,
   `profile::meeting`, `sweep`, `step-import`). Ran: the same-carrier
   populations (16,000 pairs × 3 ε), which are the ones that reach
   `one_meeting_holds_one_end`; no clean answer a member contradicts.
6. **`vertices` leaves out all and only the named ends.** *Held.* Read:
   the filter is the base's, per span. Ran: mutant `vertices` (the two
   columns exchanged) is red in five rows, none of them the new row, which
   passes `&[]` only (s9).
7. **The spline walk is untouched and no pair is read by two rules.**
   *Held.* Read only: the diff touches nothing under `walk.rs`; `closed`
   and the walk are chosen by `walked(a, b)`, one per pair. The sibling
   fault is n4.
8. **The filed row is right about what the gap backs, and its way could
   work.** *Mostly held; not settled where it says "not worked out", and
   see below for what would break it.* Read: `read_placed`,
   `posed_meetings`, the two rows it cites
   (`in_one_plane_rows.rs:1143`, `:1212`), `half_angle.rs`'s contract.
   Ran: its input table (n7). What I could not check: the 4,000-pair
   measurement, which has no script or row in the tree.
   What would break the proposed way:
   - *Opposite sides show that each span crosses the other's carrier, not
     the other's span, and not at one root.* The upper half of the 2:1
     ellipse and the line `x = 0.5` from `y = −3` to `0`: the line's ends
     are outside and inside, the arc's ends are right and left, and the
     spans do not meet (the line crosses the lower half). The row lists
     "one and the same root" as not worked out; it is the whole of the
     difficulty and not a detail, since it is what the gap reads today.
   - *A touch has no sign change*, and a near-touch has two roots whose
     cut point is itself read in the band. The row is silent on tangency;
     today's gap refuses or answers there by the same reading as a
     crossing.
   - *An end within the band of the other curve has no decided side*, and
     that is the case the ends' reading and `took_in` exist for. The way
     needs the order of the two readings said.
   - *Two ellipses* have up to four roots and no first harmonic to cut at;
     the row's cut "at the harmonic's extreme" covers a line or a circle
     against a conic.
   - *At a point scalar the gap is the only reading that refuses a root
     whose parameter is wrong.* The row says so, and its Done-when keeps
     the two rows "still refusing" while its body says they "would then
     have to test the arm's formula itself"; the two sentences ask for
     different things.
   - *The root's boxes are still consumed*: `stretches` orders meetings by
     parameter, the rings measure from the meeting's point, and
     `Hit::On`'s margin is reported. "The root's parameters are then only
     where the meeting is reported" understates that.
   - *The measurement excludes what it would need to show*: "none had a
     sine under 0.01" leaves shallow crossings, where the gap between the
     two boxes is largest, unmeasured.
9. **The tests can go red.** *Held for the answer, not for the record.*
   Six mutants of my own, each against `curve_pair`'s rows, the pair
   suites of `geom-brep`'s integration binary and all of `profile` (1,868
   rows), `quiet` also against the whole of `geom-brep`'s ci suite (4,538 with my
   probes):

   | mutant | what | result |
   |---|---|---|
   | `base` | an end read on both spans again | red: the changed row, `an_ellipse_arcs_pair_leaves_one_answer` |
   | `vertices` | the two columns of `vertices` exchanged | red: 5 rows |
   | `wrongspan` | the end's own side asked of the other span's chord | red: 4 rows, the new row among them |
   | `quiet` | the chord's escalation dropped | **survives everything** (m2) |
   | `both` | the chord asked of the start too | survives; answer-equivalent, the record gains a reading |
   | `lazy` | the chord asked only where the other span holds the end | survives (n3) |

   The body's four I did not rerun; `base` is its first.

## Spec deviations

- *Reported*: the crossing is filed and not mended (n5); one expectation
  changed; a row added for the seeds.
- *Unreported*: the verdict record at `f64` (m1); the new answer of the
  changed row leaves a reading open (m5); the walk's same fault has no row
  (n4).
- The row file `a-boxed-line-beside-an-ellipse-arc-leaves-its-own-point-open.md`
  is `status: dispatched` on `ovoid/plane-instance`, which is the PR's
  head ref. `python3 scripts/work.py lint` passes.

## Rubric

- **Idiom and structure: 4.** The change is small and goes through the
  one door (`closed`); `EndCandidate` carries the name instead of a second
  list. Against it: `read` and `read_end` are near twins, the start rule
  now has a third spelling, and a `bool` names the span.
- **Test quality: 3.** The answer is pinned (three of my mutants and the
  body's four go red), and the widened `profile` row is the right
  observation. But the record, which is what the change is for, is pinned
  only in `profile`'s one input; the new row for the chord asserts a name
  and no record, and the changed row's comment says something its
  assertion cannot check.
- **Honesty of docs and comments: 3.** The body is plain about what is
  left and files it. It overstates in three places ("no record moved" in
  the brief's wording of it, the row's "now one meeting", the comment's
  "at the line's end alone"), and two doc comments were left stating what
  the change removed.

## Style

Questions exercised: **Q1** (parallel roles), **Q2** (comments doing the
code's work), **Q3** (can the test fail), **Q4** (premises invalidated),
**Q5** (promises), **Q6** (disclosed deviations), **Q7** (how I would have
done it), **Q8** (context). The ones that matter most are marked ★.

- **s1 ★ (Q1, sure).** `crates/geom-brep/src/curve_pair.rs:1510` and
  `:1533`. `Found::read` and `Found::read_end` are the same call to
  `offer` with one side's reading swapped. The first is still the door for
  witnesses and exact roots, and rows still feed ends through it (s8), so
  there are two ways to read an end and the tree uses both. Class: a new
  door beside the old one that the old callers were not all moved to; look
  at every caller of `Found::read` in rows.
- **s2 ★ (Q1, Q2, sure).** `crates/geom-brep/src/curve_pair/span.rs:2186`
  against `:1899` (`end_rule`) and `crates/geom-brep/src/curve_pair.rs:708`.
  "A point at both ends is the start" is now spelled three times:
  `end_rule` reads start then stop and takes the first, `own_end` reads
  the chord between the ends, and `closed`'s arm for named vertices pushes
  `Hit::End(on_a)` with no such rule at all. The comment "as `Self::read`
  has it" is the reconciliation the style lane warns of. The three agree
  at `f64` in every reading I ran; nothing makes them.
- **s3 ★ (Q4, sure).** `crates/geom-brep/src/curve_pair.rs:2131`. "An end
  whose own ring is open is passed: read on the other span it is held
  already, and off it, it is in no overlap." Written when every kept end
  had been read on both spans. An end over a wide box is now a meeting
  with its own side unread, and the sentence's first half no longer
  follows from anything in the code. I found no wrong answer by it.
- **s4 (Q4, sure).** `crates/geom-brep/src/curve_pair.rs:241`.
  `Meeting::point`: "The proof is the reading that kept the meeting: it
  decided the point on each span, over the box." At an end the point is
  now decided on one span and named on the other. The next paragraph ("At
  an end of either span it is that end") half says so; the first is the
  one a reader quotes.
- **s5 (Q7, likely).** `crates/geom-brep/src/curve_pair/pose.rs:1741`.
  `of_second: bool` is branched on in `end_candidates` three times and in
  `read_end`, each time to pick `(a, b)` or `(b, a)`. A two-armed name
  would say what the `bool` means at each use. The same file already has
  another `of_second` local with another meaning (`:3071`, `:4069`).
- **s6 (Q1, Q7, likely).** `crates/geom-brep/src/curve_pair/pose.rs:1749`.
  `feet` returns candidates, and not feet; `walk.rs` has a `feet` that is
  parameters and `pose` has `foot`. Six of its seven uses wrap
  `feet(&end_candidates(..))` at once, which is the old function's
  signature kept alive for its callers.
- **s7 (Q7, likely).** `crates/geom-brep/src/curve_pair.rs:1543`–`1552`.
  Inside `read_end` a closure `read` holds a closure `contact` that binds
  a local `read`. Three things of one name in ten lines, in a function
  whose sibling is also `read`.
- **s8 ★ (Q3, Q5, sure).** `crates/geom-brep/src/curve_pair/meet_rows.rs:2635`.
  `a_candidate_with_no_window_reads_as_its_point_alone` now takes
  `feet(end_candidates(..))` through `Found::read`: a route that
  production no longer takes for ends. Its doc dropped the word "Ends"
  and kept the ends as its input. It still tests `Found::read`, with a
  population that the door no longer sees.
- **s9 (Q3, sure).** `crates/geom-brep/src/curve_pair/end_rule_rows.rs:335`.
  The new row for the seeds passes `&[]` for `vertices`, so the filter's
  move into the per-span closure, the one line of `end_candidates` that
  changed shape, is pinned by other rows only (mutant `vertices`: five
  red, none this one).
- **s10 ★ (Q3, sure).** `crates/geom-brep/src/curve_pair/end_rule_rows.rs:305`.
  The row's doc says "a chord in the band's gap included" and its second
  case is one; it asserts the name and never the record. See m2. Class:
  rows in this file read `meet(..).unwrap().points`, which cannot see an
  escalation; any claim of the form "stays on the record" wants a bracket.
- **s11 (Q1, likely).** `crates/geom-brep/src/curve_pair/either_way_rows.rs:85`.
  `ends_read` copies the first lines of `closed` (candidates, then
  `read_end` each) by hand. If `closed` gains a step before the ends, the
  rows keep testing the old prefix.
- **s12 (Q2, likely).** `crates/geom-brep/src/curve_pair/span.rs:2181`.
  `own_end`'s doc does not say that it is meaningful only for a span with
  ends; `end_candidates` is what keeps an endless span from reaching it,
  and that is in another file. "The caller must" unstated.
- **s13 (Q5, sure).** `crates/geom-brep/src/curve_pair/span.rs:41`, `:243`.
  The module docs and the predicate's doc call `SpanRead::EndChord` "a
  point stands off the span's end", a point's chord to an end. It now also
  carries the chord between the span's own two ends, a property of the
  span and of no point. One predicate name, two questions; a reader of an
  escalation cannot tell which was open.
- **s14 (Q5, likely).** `crates/geom-brep/src/curve_pair/pose.rs:885`. "An
  end is on its own span because it is that span's end, and is not read
  against it" is the rule; the exception (the chord to the other end) is
  in `span.rs` only. The module that states the rule does not state its
  one condition.
- **s15 (Q6, likely).** The filed row,
  `work/ovoid/a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes.md`.
  Its Done-when ("the two rows named still refuse") and its body ("the two
  rows above would then have to test the arm's formula itself") disagree,
  and the measurement it cites has no home in the tree. A P1 row whose
  evidence cannot be rerun.
- **s16 (Q7, unsure).** `crates/geom-brep/src/curve_pair.rs:1548`. `both`
  takes the chord's reading as a value, so it is asked before the other
  span's contact for the first span's ends and after it for the second's.
  The order of verdicts on the record then depends on which span holds the
  end, which is the kind of thing `[verdicts.consumers]` readers trip on.
  I could not tell whether any reader compares it.
- **s17 (Q8, unsure).** `crates/geom-brep/README.md`, C5 "curve pairs". I
  did not find the end's own reading stated there before or after, so no
  sentence went stale; but the page that governs the module says nothing
  of a rule that the PR body calls the change. I may have missed it.

## What I executed and what I did not

**Executed** (all in my worktree, target directory of my own):

- `geom-brep`'s ci suite at the head, ε 1e-9: 4,537 passed (the PR's
  4,533 and the four probes I had then, which do nothing unless asked).
- `profile`'s ci suite at the head, ε 1e-9: 1,065 passed (1,064 and one
  probe).
- `python3 scripts/work.py lint`: no problems.
- The probes in `crates/geom-brep/tests/review_own_point_c6_probes.rs`
  (`C6_MODE`, `C6_OUT`, `C6_N`, `C6_SEED`, `C6_SLIDE`, `C6_AXIS`,
  `C6_SAME`, `C6_BASE`) and `c6_the_rows_input_printed` in
  `crates/profile/src/validate.rs`, summarised by `review/compare.py`,
  `review/moved.py` and `review/dropped.py`.
- Six mutants, `review/mutants/`.

**How the base was read.** I built no second worktree. For the `f64`
comparison I checked the merge-base's `curve_pair.rs` and `curve_pair/`
out over the head's, built the test binary, kept it, and restored the
head's sources. I then added a switch to `closed` in my branch's copy of
`curve_pair.rs` (`C6_BASE`, off by default) that reads each end as the
base did, and checked its output byte-identical to the base binary's. The
box, `Dual` and `Sym` comparisons use the switch. The switch is on my
branch only.

**Not executed:**

- `geom-brep` at ε 1e-6 and 1.37e-12 as a suite (the two rows said to be
  red on main were not confirmed by me); `topo`, `sweep`, `editor-core`,
  `viewer`, `pncad`; clippy, the doc gate, the formatter, doc tests,
  benches, demos, the slow rows.
- The body's four mutants, except the first.
- No member check at the `Sym` lane, and only 549 readings there.
- Spline pairs: the walk was read and not run.
- No reader in `topo` was run against a moved answer; m3's reach into the
  census is by reading `meet_unlogged_past`.
- The filed row's measurement.
