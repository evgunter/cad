# Review of PR 12471: two lines in a plane are parted by the sides their ends are on

Head reviewed: `01b2a0b6bfd9d686b007ec7b91b2d54238c63c8a`. Change:
`git diff 431b877c07fe..01b2a0b6bfd9`. The PR's body was read again before
this was written (it had not changed), and the PR had no comments.

## Verdict

**NOT-MERGEABLE-AS-IS.**

The road for two lines that share no end held against everything that I
threw at it. The road for two lines that share an end clears a corner whose
shorter leg lies within the zero of the longer one, where `seg` says
*Overlap* and the reader said *Overlap* before this change. The rule asks
that the far end of *one* leg be off the other's line, and the contract
(and `seg`, and the sibling road `parted_past_ends`) needs that of the
*shorter* leg, or of both. The PR's new soundness row cannot see it: its
oracle for a shared end is an exact `== 0.0`.

Counts: **1 MAJOR, 5 MINOR, 5 NOTE**, and 19 findings in the style lane.

---

## MAJOR

### M1. A corner whose short leg is folded back onto the long one is told "the vertex alone"

**DEMONSTRATED.** `crates/geom-brep/src/curve_pair/pose.rs:2792`
(`off(a, b, held_b) || off(b, a, held_a)`), reached from
`crates/geom-brep/src/curve_pair/plane.rs:646`.

*Input.* Two lines that end exactly at the vertex that they share
(`OwnEnd::Within(0)`, which is what every line of a profile is,
`seg::Landed::LINE = [0, 0]`): the first from (−1, 0) to (0, 0), the second
from (0, 0) to (−long, off·zero), with `long` 1e-3 or 1e-2 and `off` 0.2,
−0.5 or 0.9. The second leg's far end stands under one zero off the first
leg, so the whole of the second lies within the zero of the first.

*What happens.* The far end of the **first** leg is 200 zeros (or 20) off
the second's line, so `off(b, a, held_a)` is shown and the pair is cleared
with the vertex as its only meeting. `seg::closed_contacts` says `Overlap`
for the same pair. With the sides not asked (the state before the PR) the
reader says `Overlap` too: a run, `shared: Some(Opposite)`, a meeting
`Along`. With `off` 3 zeros (in the band) `seg` is undecided, the reader
before refused (`Escalated`), and the reader now says clear.

*Where.* At ε 1e-9, 1e-6 and 1.37e-12, at `f64` and `Interval`, whichever
leg is named first. Probes: `profile::review_probe_rows::probe_seg_and_the_reader_on_a_short_leg_folded_back`
and `geom_brep::curve_pair::review_probe_rows::probe_a_short_leg_folded_back_onto_a_long_one`.

*How common under a fuzz.* Of 6,000 drawn pairs at `f64`, ε 1e-9
(`probe_what_seg_says_of_what_the_reader_clears`, seed `0x3099b600c78b3ee7`):
529 corners that the reader clears and `seg` does not, 203 of them `seg`'s
`Overlap` and 326 `seg` undecided; the far end off the other leg from 0.10
to 9.98 zeros. Among pairs that share no end: none. Over boxes, through
`Lowered` and `read` (`probe_pairs_by_the_reader_interval`, 1,500 pairs a
row): 2 to 5 corners a row cleared with a member under a zero, and **none
in any row with the sides not asked** (there the least far end of a cleared
corner is over 10 zeros). The same at `Sym<Interval>`.

*Why it is a break and not a choice.*

- The PR body says of the rule "It is `seg`'s own test", and the work row
  says "as `seg` does" (`work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md:141`).
  It is not: `seg::line_sides` (`crates/profile/src/seg.rs:2741`) needs the
  sides of both far ends decided, and sends `[Zero, Zero]` to
  `collinear_overlap`.
- The sibling road in the same module, `parted_past_ends`
  (`crates/geom-brep/src/curve_pair/beside.rs:191`), asks
  `named_ends_clear(a, b) && named_ends_clear(b, a)`.
- `[topology.census]` (`docs/DESIGN.md:1123`) gives two cells that share a
  vertex "their largest distance over the shorter cell" as the number. Here
  that is under a zero.
- The existing row `a_line_folded_back_along_its_neighbour_is_not_the_joint_alone`
  (`crates/geom-brep/src/curve_pair/in_one_plane_rows.rs:2470`) states this
  very contract, and stays green only because it names its ends as a
  body's (`joined`, `Within(1)`), which the new road does not take. The
  PR's own mutant list shows it: "the corner's condition dropped" turns
  that row red. The condition is about where a leg *ends*, and it is
  standing in for a condition on what the leg lies *along*.

*What limits the damage today.* Nobody outside tests sends two lines here
(claim 5 holds). And in a closed loop the fold is caught by a neighbour:
the side after the short leg starts within the zero of the long one, with
no vertex shared, and the sides cannot clear that pair
(`probe_a_loop_with_a_leg_folded_back_pair_by_pair`: a sliver triangle and two
quads, each still has an `Overlap` or a `Touch` at another pair, now and
before). So a loop of lines would still be refused, with another pair's
error in place of this one's. The answer for the pair is wrong all the
same, and the work row names this reader as the one that `profile` is to
switch to.

---

## MINOR

### m1. With no end shared, the sides read the ends as named, and a named end may stand off its carrier

**DEMONSTRATED.** `pose.rs:2759` (`line_ends`), `pose.rs:2770-2778`.
A first line along x whose far vertex is named 0.95 of an escalation off
its carrier's end (the reader refuses such a name only where it is *proved*
past the escalation), and a second line that runs 0.7 of a zero off the
first's carrier: now "the vertices alone"; before, a run (`shared:
Some(Same)`, a meeting `Along`) with `undecided: Some(EndStraddle)`. At
0.5 of an escalation: now clear, before refused (`EdgePairPose::Offset`).
At ε 1e-9, 1e-6, 1.37e-12. Probes `probe_a_named_end_off_its_carrier`
(geom-brep) and the tail of
`probe_the_answer_either_way_round_and_a_named_end_off_its_carrier` (profile).
The gate on `OwnEnd::Within(0)` is applied to shared ends only, so an end
that is not shared is trusted however it was named. `profile` names each
line's ends from the points the carrier was built from, so it cannot feed
this; a caller whose vertices carry a tolerance can. I rate it MINOR since
I could not establish whether a name inside the band is an input that the
reader owes an answer for. The reader before did answer for it.

### m2. The new soundness row's oracle for two lines that share an end cannot fail

**DEMONSTRATED** (by mutants). `crates/profile/src/boxed_joint_fuzz.rs:897-900`.
For a joined pair the oracle is `side(a, b, d) == 0.0 && dot > 0`, at 40
members moved by whole widths. A random draw is exactly collinear at no
member, so half of the row's draws (the joined half) assert nothing, and M1
passes through it. See claim 8: with the corner's condition dropped, and
with the vertices' meetings left out of the answer, all of `profile` stays
green.

### m3. The soundness row judges exact crossing, and the contract is a distance

**DEMONSTRATED** (by mutants). `boxed_joint_fuzz.rs:902`. For pairs with no
end shared the oracle is an exact crossing (`<= 0.0`), so a pair cleared at
a hundredth of a zero apart passes. Two mutants that clear pairs well
inside the band left this row green: the side not divided by the chord's
length, and the threshold moved from the escalation to a hundredth of the
zero. They were caught by `plane_differential` rows that the PR did not
write, and one by a `seg` row.

### m4. `turned_sides_known_to_a_wide_box_are_cleared` names a rectangle that was not lost

**DEMONSTRATED.** `boxed_joint_fuzz.rs:945`. The PR body says the row
"names two L's and the narrow rectangle that were lost". With the sides not
asked (mutant 6, ε 1e-9) the row fails at its **second** entry, an L
(`[1.003055, 0.411104]`, `EdgePairPose::Overlap`), so its first entry, the
rectangle `[0.2298, 0.0587]` ± 0.024 at turn 0.4, is cleared without the
sides too. Either the rectangle was lost at another ε or seed, or it never
was. The body's table has "not measured" for the rectangle's "before".

### m5. No row reads the answer that the new branch builds

**DEMONSTRATED** (by mutant). `crates/geom-brep/src/curve_pair/plane.rs:648-658`.
With the vertices' meetings left out of the cleared `Meetings` (a corner
then answers with no meeting at all), every row of `profile` that I ran and
all 836 of `geom-brep`'s `curve_pair` rows stay green. `profile::meeting::read`
folds "no meeting" and "the vertex alone" into `Clear`, and the PR's unit
row calls `parted_by_sides` and not the reader. My probe
`probe_pairs_at_a_point` compared the whole answers against the carriers' and
found them equal, so the code is right today; nothing holds it so.

---

## NOTE

- **n1. The verdict that the sides leave is filed under `EdgePairPose::Parallel`**
  (`pose.rs:2782`), for lines that are mostly not parallel. BY-INSPECTION
  and seen on the record (`probe_what_the_sides_leave_on_the_record`: one
  `Verdict { predicate: "geom_brep::EdgePairPose::Parallel", sign:
  Positive, role: Choice }` a call that clears).
- **n2. "It costs a tenth of the carriers' reading"** (`plane.rs:621`). On
  a star of nine lines, all 36 pairs cleared, debug build, I measured a
  sixth at `f64` (293 against 1,740 µs) and a seventh at `Interval` (689
  against 4,757). The PR's own table gives a fifth to a sixth (214 → 43,
  770 → 130). "A tenth" is not what either shows.
- **n3. The plane's normal is the literal `Vec3::unit_z()`** at the one
  call (`plane.rs:647`). BY-INSPECTION: true of `InOnePlane` as it is built
  today; the function takes `up` as an argument, and nothing ties the two.
- **n4. Two lines that share both ends are not cleared** (no side left to
  ask, `reduce` gives `None`), so they go to the carriers. BY-INSPECTION,
  correct.
- **n5. The new slow row is left out of the default nextest filter**
  (`.config/nextest.toml`, the list at `:6819`), as its siblings are. So
  the PR's only soundness row does not run in the ordinary set.

---

## The claims

| # | Claim | State | What I ran |
|---|---|---|---|
| 1 | No pair is cleared that meets past its vertex's escalation at a member | **Broken** for two lines that share an end (M1). **Held** for two that share none. | Shared none: `parted_by_sides` direct, 40,500 `Interval` boxes and 10,800 `Sym<Interval>` boxes at three ε, three sizes, three ways of moving, widths from 0 to 3 sizes, judged at every corner member by a distance oracle of mine: least distance of a cleared pair 1.000026 escalations, no member crossing, no panic. Through `Lowered` + `read` at `f64` (27,000), `Interval` (13,500), `Sym<Interval>` (2,700): the same, least 1.0006. Shared: M1. Where an end is named off its carrier: m1. |
| 2 | "Exactly at the vertex" (`Within(0)`): who says so, and is it true | **Held, with a caveat.** | BY-INSPECTION. Said by `Span::ending_at_cut` and by `SketchSpan::landing_within([0, 0])`, which `profile` gives every line. True of a profile's lines: the carrier is built from the two points. At `f64` it is true to a rounding of the carrier's evaluation, which `[simple.conditioned]` does not charge. The gate does its work: the PR's row, and mutant 2 turns two geom-brep rows red (claim 8). The caveat is M1: the gate is the only thing between the rule and the fold-back contract. |
| 3 | The same answer whichever is named first, and the carriers' whole `Meetings` where both answer | **Held.** | Order: `orders differ 0` in all 51,300 direct draws and 36,000 point draws. Against the carriers at `f64` (`probe_pairs_at_a_point`, 36,000 draws, 3 ε × 3 sizes): where both answer and no end is shared the `Meetings` are equal, `answers unequal 0`. The bit-for-bit comparison through `read` differs in 316 of 3,000 pairs now and 357 of 3,000 with the sides not asked: those are meetings that the carriers read, which differ by a rounding with the order, and are not this PR's. Where the carriers refuse and the sides clear: 61 to 107 a row of about 2,400 cleared, the pairs 1.00 to 1.41 escalations apart or corners in the band. I did not reproduce the figure 57, nor the 220. |
| 4 | Two lines so parted are one curve at no member | **Held.** | BY-INSPECTION: one line needs every end within the zero of the other's line, and the rule has one end past the escalation. Under M1's input the two are not one curve either: the first leg runs on past the second. |
| 5 | No other caller's answer moved | **Held.** | BY-READING, at the head and at main `86f1b6dd82e`: `profile::meeting::read` sends pairs with an ellipse arc only, `outline_apart::pair` is gated on an arc, `topo::chart_region::arc_pair_crossings` the same, `InOnePlane::on_record` has no caller outside tests, and main's new `topo/src/carrier_crossing.rs` does not use `InOnePlane`. Baseline of `profile`'s lib tests with slow rows at 1e-9: 166 passed, 0 failed. `geom-brep`'s `curve_pair` rows: 836 passed, 1 failed, the row the brief names as red on main. |
| 6 | The record | **Held.** | `probe_what_the_sides_leave_on_the_record`: a question that does not show the pair apart leaves nothing (0 verdicts, 0 escalations, 0 marks), also where the first question fails and the second shows it; a shown one leaves one verdict. Through the reader (`probe_the_readers_record`, and geom-brep's `probe_the_readers_record_either_road`): the verdicts read back for a pair apart, a corner, a crossing and a parallel pair are the same list with the sides asked and not, at `f64` and `Interval`. I did not run a guided replay over a box end to end. |
| 7 | The tables, for a case of mine | **Not settled.** | Cost: a star of nine lines, above (n2): the direction and rough size of the saving hold. Turned L's of my own: my probe (`boxed_joint_fuzz::probe_turned_ls_of_the_reviewers`) drew L's of which a side can vanish over the box and stopped at `Gate::VertexSeparation`; a fix needed another build, and the build queue was one to two hours. What I have: with the sides not asked, the PR's two rows of turned outlines go red (an L at `EdgePairPose::Overlap`), and m4. |
| 8 | The tests can go red | **Partly.** | Table below. |

### Mutants (env `CAD_PROBE_MUTANT`, switches in `pose.rs`, `plane.rs`)

`profile`: the rows of `boxed_joint_fuzz`, `plane_differential`,
`meeting::`, `seg::`, `validate::`, slow rows with them, ε 1e-9.
`geom-brep`: every `curve_pair::` row (837).

| | mutant | `profile` | `geom-brep` `curve_pair` | the PR's new rows |
|---|---|---|---|---|
| 1 | one end's side alone, of two that share none | RED, 7 | RED, 10 | `two_lines_cleared_over_a_box_meet_at_no_member` red |
| 2 | the corner's condition dropped | **green** | RED, 2: the PR's `a_line_that_ends_off_its_vertex_...` and `a_line_folded_back_along_its_neighbour_is_not_the_joint_alone` | `profile`'s: green |
| 3 | the side not divided by the chord's length | RED, 3 | **green** | **the soundness row green**; caught by `plane_differential` and a `seg` row |
| 4 | past a hundredth of the zero, not the escalation | RED, 6 | RED, 7 | **the soundness row green**; caught by `plane_differential` |
| 5 | the vertices' meetings left out of the cleared answer | **green** | **green** | green |
| 6 | the question not asked | RED, 2 | green (no row here needs it) | the two rows of turned outlines red |

Counts are of rows red beyond the one that is red on main. So the PR's
three mutants are each red, as its body says. Of mine, **mutant 5 is green
in both crates** (m5), mutant 3 is caught by three rows of `profile` that
this PR did not write and by none of `geom-brep`, and mutant 2 is caught in
`geom-brep` alone, by rows that read a body's edges: for the lines of a
profile, which are the ones the gate lets through, no row anywhere holds
what the corner's rule may clear.

---

## Spec deviations

Reported by the PR: none.

Not reported:

- **The rule is not `seg`'s** (M1), against the body and the work row.
- **`ending_at_cut` is used on two spans of two different carriers** in the
  PR's own row (`crates/geom-brep/src/curve_pair/beside_box_rows.rs:194-195`),
  against its doc ("a parameter that the caller has cut one curve at ...
  That the two name one parameter of one carrier is the caller's to hold",
  `span.rs:980-984`). The doc of `OwnEnd::Within` gives two makers of it
  and the new road makes it mean a third thing: "both lines end at one
  stored point".
- **`Real::min` in control flow** (`pose.rs:2786`): its doc says it is for
  bounding values, "never control flow" (`crates/geom-core/src/real.rs:1694`).
  `held_off` above it does the same, so there is precedent.
- **A measurement in a doc comment** (`plane.rs:621`, "a tenth"), with the
  timing code out of the tree by the body's own word.

---

## Rubric

- **Idiom and structure: 3.** The function is short and reads well, and it
  uses the module's `read_first`/`shown_apart`. It is also a fourth
  hand-written sides test for two lines, and it drifted from the other
  three in the one case that matters.
- **Test quality: 2.** The unit row for the gate is sharp and goes red.
  The fuzz row that carries "Soundness" asserts nothing for half its draws
  and an exact crossing for the rest; of my five unsound mutants two pass it, two pass all of `profile`, and
  one passes both crates.
- **Honesty of docs and comments: 3.** The body is candid about what was
  not measured and not traced. "It is `seg`'s own test", "as `seg` does",
  "a tenth" and "the narrow rectangle that were lost" are each stated as
  fact and each did not hold when checked.

---

## Style

Questions exercised: **Q1** (searched the tree for other sides tests of
two lines), **Q2**, **Q3** (by mutants), **Q4**, **Q5**, **Q6**, **Q7**.
**Q8**: I read `seg::line_sides`, `beside.rs`, `span.rs`' `OwnEnd`, the
in-plane rows and the design clauses named; I did not read `topo`'s
`lines_meet` beyond its signature, nor the history of PR 11943.

The few that matter most are marked **(★)**.

1. **(★) Q1. A fourth sides test for two lines, and it is the one that
   drifted.** `pose.rs:2753`, beside `crates/profile/src/seg.rs:2741`
   (`line_sides`), `crates/geom-brep/src/curve_pair/beside.rs:163-191`
   (`named_ends_clear`, `parted_past_ends`) and
   `crates/topo/src/validate.rs:13994` (`lines_meet`). Each answers "are
   these two lines apart, by their ends". The new one asks less at a corner
   than the others do, which is M1. The class is: a rule of the kernel
   written once per reader. `sure`.
2. **(★) Q5. The doc promises `seg`'s test.** PR body, and
   `work/ovoid/profile-validation-reads-its-pairs-through-the-plane-instance.md:141`.
   The code does something weaker. Whoever makes the switch will lean on
   that sentence. `sure`.
3. **(★) Q3. The joined half of the fuzz row cannot fail.**
   `boxed_joint_fuzz.rs:897-900`. An `== 0.0` on a cross product of random
   floats. The comment above it ("They lie along each other") reads as if
   the case were covered. `sure`.
4. **(★) Q2. A gate on where a leg ends is doing the work of a condition on
   what the leg lies along.** `pose.rs:2762`, doc at `pose.rs:2746-2748`.
   The doc argues the gate from "two that stand a zero off it can cross far
   down the legs", which is true, and the fold-back row is kept green by
   the same gate for another reason that the doc does not give. `likely`.
5. **Q3. The oracle for pairs with no shared end is weaker than the
   claim.** `boxed_joint_fuzz.rs:902`. Exact crossing, where the claim is
   an escalation. Two mutants pass. `sure`.
6. **Q3. The premise `met > 0` counts cleared pairs over a wide box, of
   either kind.** `boxed_joint_fuzz.rs:910-915`. It does not ask that a
   joined pair was cleared over a wide box, nor that a near-touching one
   was drawn and refused. `likely`.
7. **Q3. The row's second assertion shows that a clean corner is parted,
   not that the gate is needed for it.** `beside_box_rows.rs:191-196`. It
   uses `ending_at_cut` where the first uses `joined`, with different
   geometry as well (the second line is stored from the vertex), so the two
   assertions differ in two things at once. `likely`.
8. **Q1. The `Meetings` literal in `closed_or_parted` repeats what
   `closed` builds for the vertices.** `plane.rs:648-658`. Five fields
   spelled out, with `shared: None` and empty boxes; a field added to
   `Meetings` later must be added here by hand. Leaving the vertices out of
   it (mutant 5) turned nothing red in `profile`. `likely`.
9. **Q2. `why` does not say why.** `pose.rs:2769`: "a side of either line
   may show the pair apart, and the carriers are read whole where none
   does". `held_off`'s string beside it is a proof sketch; this one
   describes the control flow. If the string is what `read_first` shows a
   reader of the record, it tells them nothing about soundness. `likely`.
10. **Q5. Filed under `EdgePairPose::Parallel`.** `pose.rs:2782`, and the
    doc's first line names it. A record that says a corner at a right angle
    was decided by the parallel row will mislead whoever replays it.
    `likely`.
11. **Q5. "It costs a tenth".** `plane.rs:621`. See n2. A number in a doc
    comment with no row that holds it. `sure`.
12. **Q4. `OwnEnd::Within`'s doc lists who makes each value, and the new
    road changes what `Within(0)` licenses.** `span.rs:279-281`. Before it
    licensed nothing for two lines; now it is a proof obligation ("both end
    at the point, at every member"), and the doc of the type does not say
    that anything reads it this way. `likely`.
13. **Q7. `Within(0)` as a number compared for equality.** `pose.rs:2762`.
    "Exactly" is spelled as the count 0 of zeros. A `Within(0)` made by a
    caller who means "well within" is indistinguishable. `unsure`.
14. **Q7. `let (Ok(a), Ok(b)) = ... else { return false }`.** `pose.rs:2759-2761`.
    A failure of `line_ends` (a desync, by its type) is turned into "not
    parted", and the carriers' road then has to meet the same failure to
    report it. In a fail-loud codebase a swallowed `Err` stands out.
    `likely`.
15. **Q7. A `Vec` for at most two sides.** `pose.rs:2773-2778`, collected
    and then reduced twice. Small, and on the path whose point is cost.
    `sure`.
16. **Q7. `held_a`/`held_b` are rebuilt from `shared` by scanning, beside
    `at_it` which scans it too.** `pose.rs:2762-2768`, `2789-2791`. Three
    passes over a list of at most two, each in its own shape. `unsure`.
17. **Q6. "Why was not traced"** (PR body, on PR 11943 making the carriers'
    reading a quarter dearer; work row `:165`). A regression is recorded and
    then hidden by the new road. It is disclosed, and I do not think the
    disclosure makes it an improvement. `likely`.
18. **Q4. The work row's numbers come from two populations.**
    `work/ovoid/...plane-instance.md:140` ("94 of 2,821") against the body's
    table ("24" of 932). A reader cannot tell whether the loss was 3% or
    2.6% or of what. `unsure`.
19. **Q2. The module doc's new sentence is the rule's only statement of the
    corner case, and it is the wrong rule.** `plane.rs:71-73`: "Each end
    that they do not share, past the band on one side of a line, leaves the
    pair no point but the vertex". *Each* end is what would be sound, and
    the code asks for one. `sure`.

---

## What I executed, and what I did not

Executed, on the frozen head with my switches inert unless named:

- `python3 scripts/work.py lint`: ok.
- `profile`'s lib tests, slow rows with them, ε 1e-9: 166 passed, 1
  ignored.
- `geom-brep`'s `curve_pair::` rows: 836 passed, 1 failed (the row the
  brief names).
- My probes, in `crates/profile/src/review_probe_rows.rs`,
  `crates/geom-brep/src/curve_pair/review_probe_rows.rs` and one appended to
  `crates/profile/src/boxed_joint_fuzz.rs`. They print and assert nothing;
  run one with `--exact --nocapture`. `CAD_PROBE_MUTANT=6` gives the state
  with the sides not asked, which stood in for a build of the base.
- Six mutants, as tabled.

Not executed, or cut short:

- **No build of the base `431b877c07fe`.** "Before" is mutant 6 on the
  head, which differs from the base only by this PR's two source files.
- **Turned L's of my own** (claim 7): the probe stops on its own draws;
  not fixed, for want of a build slot.
- **The 57 and the 220** of the body's table: not reproduced.
- **A guided replay over a box** (claim 6): only the records were
  compared.
- ε other than 1e-9 for the mutants and the baselines. The probes for M1
  and m1 ran at all three.
- `topo`, `sweep`, `editor-core`: not built, by instruction.
- The build machine was shared: each build waited 35 to 105 minutes for a
  slot, and one was stopped at its limit while queued. That is why the
  probes were built twice only, and why a probe with a fault in its own
  draws stayed so.

The runs' output that the figures above come from is in `review/probe-logs/`
(the long fuzz logs cut down to their summary lines; names ending `-m6`
or `-before` are with the sides not asked).
