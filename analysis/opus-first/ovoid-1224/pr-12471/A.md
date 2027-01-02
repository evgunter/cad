# Review of PR 12471, two lines asked first which side of each the other's ends are on

Frozen head `01b2a0b6bfd9`, base `431b877c07fe`. Line numbers are the frozen head's. The PR's
body was read again before this was written: same head, no comments.

## Verdict: NOT-MERGEABLE-AS-IS

One MAJOR: **of two lines that share an end, the new road clears pairs that run along each
other.** It takes the far end of *either*. Only the shorter's says anything. Two lines that
share no end are sound in all that I drew, and the gain of the PR does not need the fault:
with the far ends of both asked, no wrong clear was left, and the turned outlines stay cleared.

## MAJOR

### F1. A short leg that lies along a long one is told clear (DEMONSTRATED)

`crates/geom-brep/src/curve_pair/pose.rs:2792` (`off(a, b, held_b) || off(b, a, held_a)`),
said at `pose.rs:2742-2748` and `plane.rs:71-74`.

A host from (-1, 0) to (0, 0) and a leg back from (0, 0) to (-20, 15 zeros). The leg's far end
is 15 zeros off the host's line, so the pair is clear. The host's far end is 0.75 of a zero off
the leg, so **the two lie within the zero of each other for the host's whole metre**.

| at 1e-6, 1e-9 and 1.37e-12 alike | the host's far end off the leg | the new road | the carriers | `seg` |
|---|---|---|---|---|
| leg 20 m, 15 zeros off | 0.75 zeros | Clear | a shared run | `Overlap` |
| leg 100 m, 50 zeros off | 0.5 | Clear | a shared run | `Overlap` |
| leg 1 km, 500 zeros off | 0.5 | Clear | a shared run | not asked |
| leg 2 m, 15 zeros off | 7.5 | Clear | refuse | not asked |

The first three columns are the same at `f64`, at `Interval` and over a box of `Sym<Interval>`
(vertex to ± 0.01, far end to ± 1e-3 zeros).

Drawn at `f64`, 7,000 pairs at each ε, sizes of 60 zeros to 1 km, by the number of
`[topology.census]` (of two that share a vertex, the largest distance of the *shorter* from the
other):

| cleared by the new road | 1e-6 | 1e-9 | 1.37e-12 |
|---|---|---|---|
| corner folded back (2,000 drawn), number a zero; the carriers say a run | 189 | 221 | 230 |
| the same, number in the sliver band; the carriers refuse | 306 | 310 | 310 (35 of them within my oracle's slack for 1 km) |
| any corner (987 drawn), number in the sliver band; the carriers refuse | 20 | 18 | 18 |
| corner folded back, number definite | 662 | 644 | 644 |

Why it is a defect and no matter of taste:

- It replaces an answer that the carriers have right (`Meetings::shared`, a run) with a wrong one.
- `crates/geom-brep/README.md:674` says that a reader which excuses a shared vertex "sees where it
  would excuse a fold". It does not now.
- The row that this PR edits says which number is right, at its line 284: "their largest distance
  over the shorter". By that number `seg` is right on these pairs.
- **It is not `seg`'s own test**, as the body and the row (line 141) say. `seg` counts the shared
  end as on the line (`seg.rs:2741` on: its side is `Zero`), so its `separated` is never true of
  two that share a vertex. It reads both far ends, and calls two on one line an overlap.

**What a sketch would do.** I put every pair of 20,000 drawn loops of 3 to 6 lines to the reader
in place of `seg` (a switch in `validate.rs::meeting`, on my branch). None validates that `seg`
refuses. In 50 loops, though, every pair is clear while the census number is in the sliver band.
The joint pass alone refuses those. A triangle with a base of 1 m and a height of 5.5 to 9.5
zeros is the plain case: all three pairs clear, at each ε. Where a loop's legs lie within the
zero of each other, another pair refuses it. So the switch would not accept a bad sketch in what
I drew, but the pair pass has stopped catching these, and two neighbours are told clear that
overlap.

With both far ends asked (`probe_MUT=9` on my branch) the same draws have no wrong clear, the
folded ones that are cleared rightly are as many (662, 644, 644), and the rows of this PR pass.
The cost: of 1,000 legs that run straight on it clears 477 where it cleared some 750, and the
carriers clear the rest.

**No test can see it.** `two_lines_cleared_over_a_box_meet_at_no_member` judges a joined pair by
`side(a, b, d) == 0.0` exactly (`boxed_joint_fuzz.rs:899`), which a random draw does not hit. And
`a_line_folded_back_along_its_neighbour_is_not_the_joint_alone` (`in_one_plane_rows.rs:2472`) stops
at a leg of 2 m. The same row with 20 m in its list and 0.9 of a zero is F1.

## MINOR

### F2. Two that share no end are parted by their named ends, though a carrier may stand off them (DEMONSTRATED)

`pose.rs:2762` asks `own_within` of the shared ends alone. `plane.rs:67` says that an end which
is not said to land is not assumed to, and "nothing here assumes that it has". Now this does.
At ε 1e-9, two `SketchSpan::line`s with nothing said of their ends, named ends 10.5 zeros apart,
each carrier 9 zeros off its stop, which `MeetRead::EndOff` admits: the carriers **cross**, and
`meet` says clear. The carriers' reading refuses. It is the same at 18 zeros with 9.5.

No caller reaches it: `profile`'s lines are all `Landed::LINE`, and no edge pair of two lines
comes here. The reading of a body's edges (`on_record`) would: they are within one zero of their
vertices, so there it clears carriers 8 zeros apart, which cross nothing.

### F3. Mutants that survive

`geom-brep`'s in-plane, chart and `beside_box` rows (68), this PR's two new rows of `profile` at
three seeds, and, where the last column says so, `profile`'s unit rows but those of ellipses (146):

| mutant (`probe_MUT`) | `geom-brep` | the PR's two rows | `profile`'s unit rows |
|---|---|---|---|
| 1, a shared end taken as exact whatever is said | 2 red | green | |
| 2, the same where it is said to be within any number of zeros | 1 red, the PR's own | green | |
| 3, the distance not divided by the chord's length | **green** | **green** | 3 red |
| 4, nine zeros added to the distance | 1 red | **green** | |
| 5, one end's side alone asked | 8 red | red at all three seeds | |
| 6, the first's line alone asked | **green** | **green** | **green** |
| 7, the two lines' shared ends swapped | 1 red, the PR's own | **green** | |
| 8, the shared vertices left out of the answer | **green** | **green** | **green** |
| 10, not asked | | red at all three seeds | |

**8 is the one to close**: a `Meetings` with no point, for two lines that meet at their vertex, is red
nowhere, and a reader that counts the meetings would be told that they do not touch. 6 loses clears and
says nothing wrong. Of 3, which is unsound for a line longer than a metre, and of 4, neither new row
says anything, though soundness is what the first is for.

### F4. What the docs say of the cost is not what the table says (DEMONSTRATED)

`plane.rs:621`: the question "costs a tenth of the carriers' reading". The PR's own table has 5 to
6 times at a point and 27 over a box; I measure 5, 11, 7 and 19 (unoptimised, a star of nine, all
36 pairs cleared). Nothing keeps the figure in step.

## NOTE

- **N1. One vertex held as two copies** (DEMONSTRATED). Two lines, each `landing_within([0, 0])` of
  its own copy, 9.9 zeros apart, and named shared: clear, and they cross 0.2 m down the leg. The
  carriers clear it too, so it is not new, and `sharing` says that the caller holds it. Nothing in
  `parted_by_sides`'s doc says that `Within(0)` of *two* points is not `Within(0)` of one vertex.
- **N2. The design page is silent** (BY-INSPECTION). `crates/geom-brep/README.md:734` tells of the
  spans' reading after a refusal, and not of the one that is now asked first.

## The claims

1. **No pair is cleared that meets: BROKEN for two that share an end (F1), held for two that share
   none.** The condition, derived first: with none shared, both ends of one past the escalation on
   one side of the other's line, at every member. With one shared, the far end of the *shorter* past
   it from the other segment, for which its side of the line is enough. Oracle: the census number in
   plain `f64`, over 7,000 pairs at each ε at a point, and over boxes 1,500 at `Sym<Interval>` and
   6,000 at `Interval` at each ε, each cleared pair judged at 60 members. Boxes from none to twice
   the sizes, ends together and by themselves, legs turned by up to ± 3.2 rad, lengths through
   nought. With none shared, no member of any cleared box was under the escalation. Some with a
   length through nought are cleared, rightly: every point of the leg stands off the other's line.
   Beside F1's, a few corners had a member in the sliver band because a leg itself was shorter than
   the escalation, which `Gate::VertexSeparation` refuses.
2. **Exactly at the vertex: held** where it is stated. `Landed::LINE` is stated of every line, a
   flattened arc's too, and the span is then the chord between the two stored vertices (read).
   A cut (`ending_at_cut`) is the carrier's own point; no two lines come from one today (read). Two
   copies: N1.
3. **Order, and the carriers' answer: order held, the second broken by F1.** The sides' answer and the
   whole answer's shape were the same in both orders on all of some 20,900. Where both clear, the two
   `Meetings` are the same to the last field. Where the carriers say a run, the new road says clear.
   I did not rebuild the 57 themselves. Mine of that kind (two that share none, cleared, the carriers
   refuse) have their least distance past the escalation, as 10.78 zeros, and clear is right.
4. **One curve at no member: BROKEN by F1.** `shared` is also set for a run of two lines that are not
   one over both spans (`curve_pair.rs:345`), and that is what is lost. Of two that share none it
   holds: an end past the band leaves no run over a whole overlap.
5. **No other caller: held, by reading.** On this head and on main at `cc20d524962`: `outline::meet`
   has two callers, `outline_apart::pair` and `chart_region`'s arc pairs, and each sends two straight
   edges elsewhere. `on_record` has no caller outside tests. `profile` sends lines to `seg`.
6. **The record: held.** 4,000 pairs at `f64` and 1,000 over boxes, by the new road and by the
   carriers alone. Where the sides do not answer, both leave the same verdicts and the same open
   readings. Where they do, nothing is left open, and the box's verdicts were the nominal member's on
   all 378.
7. **The tables: held for my draw.** Turned outlines, 150 of each, 1e-9: L at ± 0.1, `seg` 137, the
   reader 150; the small L at ± 0.024, 127 and 150; the rectangle 150 and 150; none lost. Cost
   against `seg`, unoptimised: 4.6, 4.3, 3.9 and 4.3 times, as the table says but over a box (6).
8. **The tests can go red: in part.** The two named mutants are red, and the corner's own fault is not
   (F1, F3).

## Spec deviations

- Reported: none as such. The body says "It is `seg`'s own test", and it is not (F1).
- Not reported: `meet`'s answer of a fold moves from a run to clear; `plane.rs`'s "nothing here assumes
  that it has" is no longer so (F2).
- **An open question with no row**: PR 11943 made the carriers' reading a quarter dearer, "why was not
  found" (the row, line 165).

## Rubric

- **Idiom and structure: 3.** Small, in the right place, and it uses the module's own readings. The
  answer's `Meetings` is built by hand in a branch at the top of a function about something else.
- **Test quality: 2.** The unshared half is pinned well. The shared half's oracle cannot fail.
- **Honesty of docs and comments: 3.** What was run and what was not is said plainly. "`seg`'s own test"
  and "a tenth" are wrong, and a premise nearby went stale.

## Style

Questions exercised: Q1 to Q8. The three that matter most are marked (*).

- (*) **An assertion that cannot fail** (Q3, sure). `boxed_joint_fuzz.rs:898-901`: half the draws of the
  new row are corners, and they are judged by an exact equality of a random cross product. Look at the
  other oracles of that file which end in `== 0.0`.
- (*) **A fourth spelling of one test** (Q1, sure). "Both ends on one side of the other's line" is now
  `seg::line_sides` (`seg.rs:2741`), `topo::validate::lines_meet` (`validate.rs:13994`) and
  `parted_by_sides`. The first two name each other as kept the same, and agree on what a shared end
  counts for. The third differs from both there, and says that it is the same. The switch takes one of
  them away, and nobody has a plan for topo's.
- (*) **A premise that went stale** (Q4, sure). `plane.rs:67-68` and `README.md:674`, as F1 and F2 say.
- **The reason given is not a reason** (Q2, likely). The `why` at `pose.rs:2769` says what is read next
  where nothing is shown. `step` asks why the answer does not rest on the question. Here it was the
  place to say that both roads give one answer, and they do not.
- **A sentence that hides the gap** (Q2, sure). `pose.rs:2744-2746`, "has the end they share on it and no
  other point, as two lines that are not one have", is hard to parse. Read slowly, it speaks of points
  in common and not of distance, which is what the module answers everywhere else.
- **The name `off` and its `held: [bool; 2]`** (Q7, likely). Two arrays of booleans matched by position to
  two ends, each made for the other's call. A mutant that swaps them is red in one row alone.
- **A `Vec` for at most two numbers, and an `Option` least of it** (Q7, unsure), in a function whose point
  is that it is cheap.
- **`up` never varies** (Q7, likely). Its one caller outside tests passes `unit_z`, and the spans are in
  `(x, y, 0)` by the module's own rule.
- **`Meetings { shared: None, .. }` by hand** (Q1, likely), beside a like literal at the end of the same
  function. "The shared vertices and nothing else" wants one maker.
- **A row in the wrong file** (Q5, sure). `beside_box_rows.rs:170` tests `pose.rs`, at `f64`, with no box,
  in a file whose header is of the walk past a shared end over a box.
- **`met`** (Q5, sure), `boxed_joint_fuzz.rs:910`, counts the pairs cleared over a wide box and not those
  that meet.
- **`nextest.toml:6819`** (Q5, sure) says 15 to 75 s for five rows, and 4 s for one of them.
- **Numbers that nothing takes again** (Q6, likely). The cost table is in a tracker row, and its timing
  code is not in the tree, as the body says. The outlines' table can be made again.

## What I executed

- `geom-brep` and `profile` unit test binaries, built at the frozen head with my probes and mutants in
  them. With no mutant chosen the code is the PR's.
- Probes, in `crates/geom-brep/src/curve_pair/rev_probe_probes.rs` and `crates/profile/src/rev_probe_probes.rs`,
  run by `cargo test -p <crate> --lib probe_ -- --nocapture`. The mutants are chosen by `probe_MUT`.
- With no mutant: the 68 rows named in F3, and `profile`'s unit rows but those of ellipses, green at 1e-9.

Not executed: the integration tests of either crate, `topo`, `sweep`, `editor-core`, clippy, the gates,
an optimised timing, and a build of the base (the carriers' road alone stands for it). The rows were not
run at 1e-6 and 1.37e-12; my probes were.
