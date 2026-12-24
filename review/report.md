# Review of PR 10614: validation reads an ellipse arc's pairs

Head reviewed: `3b19c3d0209504abca12a9e67794f1f45010fcfb`, on base `9260f6b234`.

## Verdict: NOT-MERGEABLE-AS-IS

Two loops that are not simple validate at this head. 2 MAJOR, 6 MINOR, 7 NOTE; 11 style findings.

What is sound: the wiring reads real crossings, touches and overlaps rightly
away from a shared vertex, no sound ordinary drawing refused, and no line or
circle-arc answer moved by a byte. Both MAJORs are at shared vertices.

The probes are `crates/profile/tests/review_10614.rs` (`r1` to `r14`; they print
and do not assert). The mutants are `review/mutants/`. Run one with
`cargo test -p profile --test all review_10614::r14 -- --nocapture`. ε is 1e-9
unless said; "both lanes" is `f64` and `Interval`.

## MAJOR

### M1. A crossing beside a shared vertex validates. DEMONSTRATED, sure

`crates/profile/src/meeting.rs:91-103` and `:150`

`shared_at` excuses every meeting that the reader names at the two shared ends,
whatever its kind and however far it runs: `(Some(at), _) => CKind::SharedVertex`.
The reader names a crossing there when the two spans stay within ε of each other
from the vertex to the crossing. So a neighbour that folds back over the arc,
leaves it by less than ε, crosses it and then runs clear on the far side is
excused as the shared vertex.

**Smallest input** (`r14`): the ellipse arc centred at the origin, turned 0.4, axes 2 and 1,
phase 0.5, sweep 1.2; then a line of length 0.5 back from its end, 1e-6 rad
off the tangent, into the arc; two more lines close the loop.

| Host | Answer, both lanes |
|---|---|
| ellipse arc | **VALID**, no tangent joint or cusp recorded |
| circle arc, radius 1.5, same drawing | `TangentialContact` |

**A longer one** (`r1`, "blunt L"): host arc of axes 2 and 1, phase π/2 − 1.2 to
π/2, and a line back from its end with a lens 0.3ε thick. The line is within the
lens to about 1e-4 m, crosses, and is then 3.1e7 ε clear on the other side.
VALID, both lanes. On circles the same folds give `TangentialContact` or
`Crossing`, never VALID.

**How common** (`r3`, 3000 random folds that change side exactly once, end over
100ε clear, and leave a lens under 1ε before the crossing):

| Second segment | VALID | Refused |
|---|---|---|
| line | 435 | 38 |
| circle arc | 184 | 158 |
| ellipse arc | 0 | 351 |

The farthest crossing let through is 3.5e-4 m from the joint for a line (both
lanes) and 1.4e-3 m for a circle arc (`f64` only). At ε 1e-6 it is 1.1e-2 m,
both lanes. No fold with a lens of 1ε or more validated.

**Weigh this:** moving the drawing by under ε removes the crossing. I still call it a MAJOR,
because `seg` refuses the same on circles, because
`rejections.rs`'s `a_cusp_on_near_concentric_carriers_refuses_its_crossing` pins
that refusal, and because the brief names it as one.

**The reader's part, apart.** The folding is in `joined_to_ends`, `run_from` and
`run_joins` (`crates/geom-brep/src/curve_pair.rs:1382-1520`), and
`a-meeting-does-not-say-how-far-its-stretch-runs` (P0, on PR 10651's branch) files
it. That row says that "a pass that excuses the meeting at the shared vertex
accepts them". This PR is such a pass, and its body says that no limit "lets a
wrong profile pass".

### M2. A loop of three arcs doubled on itself, with no width, validates. DEMONSTRATED, sure

`crates/profile/src/validate.rs:2755`, on the claim at `:2719-2721`

`judge_opposite` exists to read a triangle's third corner against the segment
opposite. This PR skips it for a pair on the planar reader, since that reader
"reads every end of each against the other, and how the two run between them".
It does not report them: the far end is joined by a run within ε to the shared
end, and the pair answers one meeting there, which M1's line excuses.

**Input** (`r4c`): an ellipse arc and two circle arcs back over it, the whole
loop within 0.43ε of that one arc and 4.66e-4 m long. VALID, both lanes. Each row
is centre, then turn and semi-axes or radius, then start and sweep:

```
Ellipse (0,0), 0, 1.0, 1.0050954005628465, 5.240484518377686, 0.0004657155350836868
Circle  (0.6795514412585392,-1.1665571641891626), 0.34625441276792746, 2.101522281207024, 9.548709014777063e-5
Circle  (0.001343288371174589,-0.011066983753962312), 0.9935679104414935, -1.0400519888440756, -0.0004360616388087398
```

6000 draws of loops 8 to 30 √ε long: 55 VALID at `f64`, 51 at `Interval`. The
same draws on circles: none VALID. At ε 1e-6 such loops are up to 1.7e-2 m long.

It breaks `validate.rs:178-179`: "A loop within ε of itself throughout refuses
there: a vertex of it stands within ε of a segment that it does not end." A
two-segment loop of the same kind does refuse (the PR's
`two_ellipse_arcs_a_hair_apart_do_not_validate`).

## MINOR

**m1. `PairUnread::Kind` is reached, and dropping it accepts a crossing.**
DEMONSTRATED, sure. `meeting.rs:157`. The body says that "no drawing I tried
reaches" it. `r14`'s line at 1e-4 rad reaches it in both lanes
(`why: Kind`). With mutant 08 (the refusal dropped) that crossing loop
is VALID, and the whole suite's ellipse rows stay green.

**m2. That refusal's recourse leads to the wrong answer.** DEMONSTRATED, sure.
`meeting.rs:58`. It says "loosen the tolerance, as a last resort". The same
drawing at ε 1e-6 is VALID, by M1. On a circle at 1e-6 it is `TangentialContact`.

**m3. Two arcs of one ellipse are recorded as tangent carriers and not the same
one.** DEMONSTRATED for the record, by inspection for its reader; sure.
`seg.rs:1810-1813` allows this because "No validated loop holds two, their pair
being unbuilt". This PR makes that false: `r10`'s two halves and three thirds
validate, and every joint is `JointCarriers::Tangent`.
`editor-core/src/coincide.rs:2317-2322` turns that into `Relation::Tangent` for
the coincidence rows, where two arcs of one circle give `SameOriented`. It is a
*Not yet* whose reason has gone, so the code needs the reading, or the note a row.

**m4. `seg`'s module doc still says that no reader takes an ellipse pair.**
BY-INSPECTION, sure. `seg.rs:25-28`: "a pair with an ellipse arc in it, and a ray
against one, are read by neither; each answers that it is unbuilt". It was
edited here to drop one of its two names, and links the row that this PR does.

**m5. Four more mutants stay green, and the body reports two.** DEMONSTRATED,
sure. In `meeting.rs`: `beside_shared` always true (03) and always false (04),
so no row tells what it is for; the run that a refusal had already found dropped
(10); a touch's escalation answered as unread (11). The author's two are 01, and 07 and 08.
So seven of the 21 I ran are green. No row at all folds a neighbour back over an ellipse arc.

**m6. 149 ms is per evaluation, and a drive evaluates per leaf.** BY-INSPECTION
for the count, measured for the cost; likely. `drive.rs` replays the document at
`Sym<Interval>` on every leaf, up to `DEFAULT_MAX_LEAVES` = 65,536, and
`wire_profile` validates the profile each time (`wire.rs:2434`). Ten validations
in one symbolic session cost 1.87 s, so none is reused. No sweep takes an
ellipse yet, so nothing pays it today. The body gives the single figure only.

## NOTE

- **n1. Reader or base, not this PR: a slow row is red.** DEMONSTRATED, sure.
  `curve_pair::thin_far_rows::a_thin_far_ellipses_level_reads_no_definite_verdict_against_the_truth`
  answers 936 reads and is pinned at 920, at this head and at `9260f6b234`
  alike. It finds no wrong verdict. It is in the slow set, which the body says
  was not run.
- **n2. A sound clearance of 10ε to 30ε is often `MeetingUnread`.**
  DEMONSTRATED, sure. `r9`, `f64`: 50 of 108 circles and 48 of 105 ellipses held
  that far off an ellipse arc. The body's limits do not list it. From 30ε all were read.
- **n3. Joints within about 1.5° of smooth, or 1° of a cusp, can refuse at
  1 mm.** DEMONSTRATED, sure. `r5`: 5 of about 325 sound random loops, `f64` and
  `Interval`. In `r7` circles refuse at the same angles or sooner. Not in the body's limits.
- **n4. At ε 1.37e-12 some sound shapes refuse at `Interval`.** DEMONSTRATED,
  sure. `r6`: 81 of its `Interval` runs, mostly at 100 m. Of the 42 that it printed, 21 are
  the landing check's, which this PR did not write. One, two half ellipses 1 km off, refuses reversed and
  validates forward. `f64` had none.
- **n5. Ellipse against ellipse** let no fold through in `r1` or `r3`. I do not
  know a reason that it cannot.
- **n6. The row's status** is still `dispatched`, with "what is true when it is
  done" listing containment that its later section leaves out. BY-INSPECTION, likely.
- **n7. The `Escalated`-only arm** (`validate.rs`, containment under a recorded
  structure) is as the body says. BY-INSPECTION, sure.

## The claims

| # | Claim | Result | What I ran |
|---|---|---|---|
| 1 | No loop with a crossing, touch or overlap validates | **Broken** (M1, M2) | `r1`–`r4c`, `r14`. Away from a shared vertex it held: 4000 faults poked through an arc (`r8`), 400 random loops against a polyline oracle (`r5`) |
| 2 | A shared vertex is excused only where that is all it is | **Broken** (M1) | same |
| 3 | A sound profile validates | **Held**, with n2 to n4 | `r6`: 14 shapes, 4 sizes, origin and 1 km, turned, reversed, axes swapped, both lanes, three ε. The other refusals are near-full arcs whose closing line is itself in the band |
| 4 | Decided outranks refused; a decided part is never false | **Held** | mutants 02, 09, 21 red; `r9`, 3000 clear shapes, no false verdict |
| 5 | The new refusals are treated as undecided, with a way out that works | **Held** for treatment (read only: the driver's other arm bisects; Python's two tags; lint; viewer). **Broken** for the way out (m2) | `r10`, `r14` |
| 6 | Boxed neighbours validate, to what the PR says | **Held** | `r11`: height validates to ±0.1, except beside an ellipse at ±0.1; any width refuses at the landing check, as disclosed |
| 7 | No `NearFullArc` is needed | **Held** | `r6` near-full and whole shapes; the PR's row |
| 8 | Joints read the ellipse's own tangent and arm | **Held** | `r10` smooth joints found, `r14` cusp found and recorded as on a circle, at four angles each way. m3 apart |
| 9 | No line or circle answer moved | **Held** | `r12`: 4600 answers with their decision logs, about 23.5 MB, byte-identical between base and head, both lanes |
| 10 | Nothing validates at `Sym<Dual64>`, no page promises it | **Held** | read only (search) |
| 11 | Costs as stated | **Held** for one bud: 0.12, 1.5, 143 ms, release. Not settled for a document (m6). Two half ellipses cost 356 ms, more than the bud | `r13`. Build times not re-measured |
| 12 | Lowering is exact | **Held** | read; `r6`'s swapped axes and both senses; mutants 17, 18, 20 red |
| 13 | The rows can go red | **Partly** (m1, m5) | 21 mutants, 14 red |
| 14 | Differences from the spec are sound and all disclosed | **Held**, with n6 | read only |

## Spec deviations

Reported: a refusal in the band is `MeetingUndecided` and not `Escalated`;
containment is left out. Both sound.

Not reported: the row asks to lower to `SketchSegment` and to give
`SketchSpan::of` an ellipse arm; the PR adds `SketchSpan::ellipse` beside
`arc` and lowers straight to spans. Fine as built. "At every lane scalar" is met
at `f64`, `Interval` and `Sym<Interval>`.

## Rubric

- **Idiom & structure: 4.** One routing function, one lowering, one mapping, each
  exhaustive; a stray `CKind` round trip and a second vertex test remain.
- **Test quality: 3.** Good pair rows in both orders and lanes, but no fold at a
  shared vertex, which is where the new code decides anything of its own.
- **Honesty of docs & comments: 3.** The body states costs, a narrowing and two
  green mutants plainly. "None lets a wrong profile pass", "reads every end of
  each" and "no drawing reaches" are false.

## Style

Questions exercised: Q1 to Q8. The first three matter most.

1. **Two rules for "at the shared vertex"** (Q1, sure). `meeting.rs:91` and `:105`,
   `validate.rs:2684`. The README and the body say that names tell it, not a
   distance. A `Touch` that `beside_shared` finds is handed on, and `judge_pair`
   then asks `Gate::ContactAtSharedVertex` its distance. So for ellipse pairs
   both rules act, and the prose describes one.
2. **A comment stands in for a check** (Q2, sure). `validate.rs:2719-2721` states what the
   reader does in another crate, and nothing holds it. It is M2's cause. The same
   claim is repeated at `seg.rs:3117-3119` and `:3304-3307`.
3. **`(Some(at), _)`** (Q2, sure). `meeting.rs:150`. The kind is discarded without a
   word on why it cannot matter, in the one arm that forgives. An `Undecided`
   meeting there is excused too.
4. **`MeetingUndecided` beside `Escalated { SegmentPair }`** (Q1, likely). Two
   variants for one thing said to the author. A consumer that matches the older
   one alone misses the other, and the containment arm already does.
5. **`contacts` rebuilds a `Meetings` from a refusal's three fields** (Q1, likely).
   `meeting.rs:131-141`. "What was decided, and perhaps a fault" is one shape
   that the reader returns as two, and each caller will write this again.
6. **`beside` is set and never read** (Q2, likely). `meeting.rs:138` and `:147`.
   "`beside` is empty: no line or conic meets itself" is an invariant with no
   assertion. If it fails, a meeting is lost silently.
7. **`ellipse_pair_reached` is an `unreachable!` kept by prose** (Q2, likely).
   `seg.rs:3308`. Its doc argues across two functions in two files, and mutant 16
   shows that one missing guard makes it a panic in validation. The routing could
   carry the narrowed kinds in its type.
8. **The class of m3 and m4: "unbuilt" said as a reason** (Q4, sure). Two
   sentences leaned on the pair being unbuilt and were left. The search that
   found the old variant's name could not match them.
9. **`impl PairRefusal` for tests is in `meeting.rs`** (Q1, likely).
   `meeting.rs:195`. The type is in `seg.rs`, and so are all its callers. It
   moved for no reason that I can see.
10. **The band rows name no figure** (Q3, Q6, likely). `a_shallow_crossing_is_never_clear`
    and `two_ellipse_arcs_a_hair_apart_do_not_validate` accept any refusal, so the
    "50ε", "100ε" and "10⁴ε" of the body can degrade with every row green. No row
    holds the 149 ms either.
11. **How I would have done it** (Q7, unsure). The routing sentence, the *Not yet*
    and its link are written out in `seg.rs`, `validate.rs`, the README and
    `meeting.rs`. When the last pairs move, four places change; one would do.

## What I ran, and what I did not

Ran, locally, dev build unless said:

- `profile`'s own suite at ε 1e-9, 1e-6 and 1.37e-12: 822 integration and 100
  library rows green at each, the three rows over symbols included.
- My probes `r1`–`r14`: `r3`, `r4c`, `r6`, `r8` and `r14` also at ε 1e-6, `r6` also
  at 1.37e-12. `r13` in release.
- `geom-brep`'s `curve_pair` library rows at this head: 492 green, one red (n1),
  which I also ran on the base.
- 21 mutants. The first two ran against all of `profile`'s suite. The rest ran
  against its `ellipse` and `pair_contact` rows, and three of them also against
  `geom-brep`'s `curve_pair` rows. A mutant named green could still be red elsewhere.
- `work.py lint`: clean.

Not run: the suites of `topo`, `sweep`, `editor-core`, `pncad` and `pncad-py`, the
viewer, the rest of the slow set, clippy, the doc tests, the gate scripts, and
the build times. `r8`'s filter leaves out faults
pushed so far that the shape may be wholly through the arc; of the rest none read clear.

Isolation: I read the PR's body, and PR 10651's body and its row as the brief
allows. I opened no other review branch and no comment on the PR. No limit or
outage cut anything short.
