# Review of PR 10227: a spline carrier runs back exactly, so `Curve3::reversed` is total

Reviewed commit: `d54fdb2ff6bbc518c3db596d0f187404489ef6e9` (merge base with
main: `7e98e359c2`). Full review: the seven claims, then the style lane.

## Verdict

**APPROVE-WITH-FIXES.**

The code change is right. `NurbsCurve3::reversed` is the old
`reversed_column` moved, every caller that lost an arm computes what it
computed before, and the import arm that used to refuse `internal:` now
builds a body with the right volume that also survives an export and a
re-import. I found no wrong body and no caller that reads a turned
carrier on the old domain.

The fixes are to the test and the prose, not to the code:

1. The new import test does not do what its name and header say. Both
   of its file statements take the reversal arm; neither reads the
   unturned one (M1 below). A four-case version that reads both arms is
   attached and passes.
2. `boolean::fate::along_spec` does not build an edge on a spline, as
   the PR body and the closed GERM row say it does. It refuses
   differently, on a path nothing reaches yet (M2).
3. The tracker's trace of `#351` names the wrong cut (M3).

**The gate has not run.** All 21 hosted checks on the head are
`skipped` (the PR is a draft). The local evidence in the PR body covers
clippy for the workspace and the two demos, the fast set of five crates
at the default ε, and 547 tests of the touched files at three ε. It does
not cover the fast sets of the crates that depend on these (mesh,
editor-core, viewer, step-export, python), the `interval` job, the doc
tests or the tools. `Curve3::reversed`'s signature change is
compile-checked by clippy `--all-targets`, and I found no test in the
tree that pins either of the two messages this PR retires, so I expect
those jobs green; that is an expectation and not a run. This verdict
holds once a hosted run on the merge head is green.

## What I executed

All on this box, on the frozen head unless a row says the merge base.
I did not rerun the suites the PR body lists.

- **A probe of the reversal** (`geom-runs-back-on-every-knot-vector.patch`):
  240 nets, degrees 1 to 4, zero to five interior knots at every
  multiplicity up to the degree, domains that start at `+0.0`, at
  `-0.0`, that end at a zero and that hold one inside, rational and not,
  each at `f64` and at the interval scalar. Passes.
- **Planted faults**, each against the geom row, my probe and the import
  test (table under claim 5).
- **The whole `step-import` test binary, slow tests included, under a
  planted fault** that turns every forward-running built spline: 350
  passed, 0 failed.
- **An import of every `.step`/`.stp` fixture** in `step-import`, with a
  print in `running_with`, to find which files reach which arm.
- **A mirrored fixture**: the PR's wedge stated inside the drum. Both
  statements import, through the unturned arm.
- **An export and re-import** of both wedges.
- **The `#351` trace**: `gripper_trigger.step` at its declared ε_in and
  at four overrides, with the escalating predicate printed, the in-band
  first cut printed, and the tracker's trial change to `Sweeper::tiled`
  applied.
- **A Boolean at a spline fate edge**, by a delegated probe whose runs
  I read and whose one inferred cause I checked in the source: 90
  Booleans with a print in `along_spec`, and the edge door driven
  directly (claim 3).
- **The timing of `one_segment_loop`** on both commits (claim 7).

## The claims

### 1. `NurbsCurve3::reversed` rounds nothing — holds

DEMONSTRATED for `f64` and `Interval`; BY-INSPECTION for the symbolic
and dual scalars.

`crates/geom/src/curves/nurbs.rs:2227`. The knots go through
`Knots::negated` (`0 − k` per held value, the runs reversed), the
control points are copied in reverse, and the weights are re-indexed
with their value channel (`Weights::selected`). Nothing is computed but
the negation. Over the 240 nets of the probe:

- every knot of the result is `0 − k` of the source's, bit for bit, and
  none is `-0.0`;
- every control point and weight is the source's, bit for bit, read
  back;
- the result is what the validating door (`NurbsCurve3::new`, which the
  old `reversed_column` went through) builds from the same parts, and
  bounds its speed to the same bits, so the move from `new` to
  `from_validated_parts` dropped no state;
- the point at `−t` is the source's at `t` (within 1e-10 at `f64`), and
  the tangent is its negative;
- twice reversed is the source by value, and bit for bit in the net.

**Corrections to the dispatch.** There is no unclamped knot vector to
try: `KnotVector` and `Knots` have only clamped constructors. And "twice
reversed is the original" holds under `==`, not bit for bit: a `-0.0`
knot comes back `+0.0`, as the doc comment says.

### 2. Every reader takes its parameters from the turned domain — holds

BY-INSPECTION, with the import path DEMONSTRATED.

- `step-import`: after `running_with` the carrier is read only by
  projection (`param_at`, `spline_end_param`, `span_on`, `gap_to`) and
  by `params` (`build.rs:2749`), which takes `(lo, hi)` from
  `n.domain()` and projects the two built ends. No reader assumes a
  domain from 0. The edge is adopted as `Intersection` with a `Witness`
  selector at the carrier's own middle (`adopt.rs:342`), which names no
  direction. No `IsoMap` exists on this path. Demonstrated: the outside
  wedge's edge sits on `[-1, 0]` with `params = (-1, 0)`, and the
  carrier's points at those two parameters stand 4e-13 m and 4e-12 m
  from the edge's start and end vertices.
- `fate::along_spec` negates and swaps the interval beside the reversal
  (`fate.rs:1340`). Its description is `restated_in_chart`'s, a `Chart`
  with no image, so nothing cached for the forward carrier travels.
  (The door then refuses a spline under that description: claim 3.)
- `chord_join::carried_chord_spec` keeps the certificate on the forward
  arc (`SplineArc::of_section`) and hands the chord the reversed
  carrier on the negated interval. That is what it did before this PR.
- `column_carrier`, `offset_derive::running_as` and
  `replace_face::plan_edge` call the same function under its new name.
- Export: the reversed carrier is written with its negative knots and
  re-imports to the same volume (both wedges, run).

### 3. `along_spec` builds a correct edge where it refused; no other caller changed

**The parity half holds** (BY-INSPECTION, sure). I read every changed
caller against the merge base:

| caller | before, on a spline | now |
|---|---|---|
| `chord_join::carried_chord_spec` | `reversed_column(&piece)` where `!up` | `forward.reversed()`, the same net |
| `chord_join::run_back` | its own `Nurbs` arm, `reversed_column` | `spec.carrier.reversed()`, the same net |
| `chord_join::oriented_arc`, `chord_spec` | conics and lines only | unchanged |
| `shell::along` | `stretch` answers `None` first (`param_near` has no spline arm) | the same `None`, one line later |
| `blend::surgery` `placed` | `window(&curve)?` returns before the reversal | unchanged |
| `blend::open::end_face` | `placed.conic()` is `None` before the reversal | unchanged |
| `offset_derive`, `offset_axial`, `junction`, `contact` | closed forms only | unchanged |
| `boolean::fate::along_spec` | refused `ClassificationInvariant` | returns a spec the edge door refuses (below) |

`chord_join` losing its own spline arm is the same computation.

**The `along_spec` half does not hold as written: it builds no edge on
a spline. It trades one refusal for another, on a path no Boolean I
could construct reaches.** DEMONSTRATED for the door and for 90 Boolean
runs; BY-INSPECTION for why.

- **The door refuses the spec `along_spec` now returns.** The spec is
  `restated_in_chart`'s: a `Chart` with `image: None`.
  `resolve_spec` (`crates/geom-brep/src/certify.rs:5401-5411`) returns
  `CertifyError::Unimplemented` for a `Curve3::Nurbs` carrier under
  that description, and its comment says why: "A `Nurbs` carrier under
  a chart description whose image would have to be DERIVED stays
  refused". A probe that hands `Construct::mef` a rational quadratic
  lying in a brick's top face, under `EdgeDescriptionSpec::chart`, gets
  `DescriptionUncertified { error: Unimplemented }` forward on
  `[0.5, 3]` and run back on `[-3, -0.5]` alike
  (`boolean-at-a-spline-fate-edge.patch`, its `g_` test). So where the
  arm used to answer `ClassificationInvariant` for a spline run back,
  it would now answer the Euler door's refusal, which is what a spline
  run *forward* already got there. An ellipse differs: its image is
  derived.
- **No Boolean reached the arm with a spline, in either sense.** With a
  print on every call of `along_spec`, 90 runs (15 poses, three
  operations, both orders) over five families: a half wavy loft's
  planar face with spline rims against a brick's face in its plane
  (flush, partly overlapping, at a corner, touching); the half loft
  against the whole; a drum with a cross bore against a coaxial
  cylinder at four heights; a ball with an off-centre bore against the
  same ball; two wavy lofts wall to wall. Every one refused earlier, as
  `SplineCrossingUnsettled` (`Tangency` or `Floor`), in the edge × face
  sweep: a spline edge lying in a partner's face is refused before any
  fate is read. The print is live: the existing
  `curved_coincident_fates` rows reach the arm 110 times on lines and
  circles, and four times on the `_ =>` arm, forward. The control pose
  with a circular rim builds at tier 3 with the closed-form volumes.
- So "no test cuts at such an edge" is true because nothing can yet,
  and nothing here is a wrong body. The merge base was not run for
  these poses, since none reached the arm.

### 4. Turning the carrier is right for each description that reaches `running_with` — holds

BY-INSPECTION (sure), and DEMONSTRATED for the section.

`running_with` has three callers. `tangent` hands it a line or a
circle, `deferred_carrier` a generator of an analytic surface, and
`served_pair` a component of a marched section, the only spline. All
three are descriptions of a locus by its surfaces (`Intersection`,
`Tangent`, `Chart`/`Wrap` on a closed form), none of which states a
direction, so turning the carrier changes no statement.

A wall's own row cannot arrive: a pair with a spline wall goes to
`spline_pair` (`build.rs:604`), which never calls `running_with`, and
`column_carrier` is the only maker of an `IsoMap`.

### 5. The two new tests go red for the faults that matter — the geom row does; the import test reads one arm only

| planted fault | geom row | my geom probe | import test (PR) | import test (attached) |
|---|---|---|---|---|
| weights not reversed | red | red | not run | not run |
| control points not reversed | red | red | not run | not run |
| knots not negated | red | red | red | not run |
| `Curve3::reversed`'s spline arm returns the curve | red | red | red | not run |
| `running_with` leaves the carrier unturned | green (not its subject) | green | red | red |
| `running_with` turns a forward-running spline too | green | green | **green** | red |

The last row is finding M1.

### 6. The refusal `gripper_trigger.step` now meets, and its trace

DEMONSTRATED, with two corrections.

What holds, each run here:

- The file passes `#345` (the print in `running_with` shows it take the
  reversal) and refuses at `#351` with
  `the distance 9.999999998390214e-5 m (… EdgeOnDescription)` at its
  declared 1e-5 m.
- At ε_in overrides of 5e-6, 2e-6, 1e-6 and 1e-7 the number is
  4.99999999862042e-5, 1.999999999428254e-5, 9.999999991432552e-6 and
  9.99999984331243e-7: just under ten times ε_in each time.
- The escalating predicate is `ruling_cut`, reported by `ambiguous`
  (`build.rs:456`) as `Reading::EdgeOnDescription` whatever it read.
- `#351` is a cylinder (axis along x through y = 28, z = −10.3) against
  a cone (axis along x through y = 34, z = −10.3), and its end vertex
  `#288` is `(54.95, 31, −10.3)`: on the plane of the two axes.
- With `tiled` changed as the row describes (a first cut placed where
  both sheets' side of the ball decides too, else where the
  discriminant alone does), the file passes `#351` and refuses at
  `#393`, a cylinder and torus tangency with no closed-form locus.

**Correction to the dispatch.** The refusal is not "a true statement
about the edge", and the PR does not say it is. The number is no
distance between the edge and its description, and the recourse the
message prints (import with ε_in below 9.99e-6 m) does not help, as the
four overrides show. What is true is that the refusal is typed, is the
open row's defect, and is pinned to that row.

**Correction to the trace** (finding M3): the cut that stands in the
band is not `φ = 0`.

**Not checked:** the row's statement about `AeroFrame_Cap.step`'s
`#923` under the trial change. That file is not in the tree.

### 7. Is `one_segment_loop`'s slowness at 1e-12 this PR's?

**No. The test is as slow on the merge base, and it passes on both.**
DEMONSTRATED.

`one_segment_loop::every_one_segment_circle_stack_builds_at_every_degree`,
run alone from the `sweep` test binary built with `--release` (the
nightly's profile), the two commits side by side on this 4-core box:

| ε | merge base `7e98e359c2` | head `d54fdb2ff6` |
|---|---|---|
| 1e-9 | 70.66 s, passes | 69.91 s, passes |
| 1e-12 | 660.73 s, passes | 659.40 s, passes |

So the test costs about nine times as much at 1e-12 as at 1e-9 on main
already, and this PR moves it by under 1 %, in its favour. By
inspection that is what to expect: the reversal the loft's wrap edge
takes is the same net built through `from_validated_parts` in place of
the validating door.

The PR body's 34 minutes without a finish were, I take it, in the dev
profile; I did not time that profile. With the one test of the
547 that was stopped now seen to pass at 1e-12 on the head, the body's "546 pass" is
complete in the optimised build. An 11-minute test at one ε row is
worth a row of its own if it has none; I did not look for one.

## Findings

### MAJOR

None.

### MINOR

**M1. `a_section_edge_imports_in_either_sense` reads the reversal arm
twice and the unturned arm never.**
`crates/step-import/tests/a_section_edge_printed_against_its_build_is_carried_on_it_run_back.rs:1-9, 262-314`.
Sure. DEMONSTRATED.

The header says "Which statement that is follows from the march, so the
file states the arc each way in turn", and the last assertion is
`run_back.contains(&true)`. Both statements return `true`: each imports
on `[-1, 0]`. The pair is read in the order of the edge's two uses,
which turns round with the printed arc, so the march turns with it and
the reading is `Negative` both times. Which arm is taken follows from
which side of the drum the wedge stands on.

So no test reads a body built on a marched spline left in its own
sense. With `Ok(Sign::Positive)` changed to turn a spline too, the
whole `step-import` binary passes, slow tests included (350 of 350).
The only fixture edges that take that arm are `TAIL_TURBINE.stp`'s
`#170`, `#217` and `#544`, and that file refuses at `#170` for another
reason either way. The arm itself is not this PR's code, and before
this PR no marched spline imported at all, so this PR is where the gap
first matters: it adds the first importing fixture and says it covers
both senses.

The wedge stated inside the drum (the same faces seen from their other
side) takes the unturned arm in both statements and imports at
10.5457426965 mm³ against 10.5457426968. `step-import-both-arms.patch`
makes the test four cases, asserts the domain's sign per side of the
drum, and replaces `t0 < t1` (see S3) with the carrier's points at the
edge's two vertices. It goes red under both `running_with` faults and
runs in 3.0 s.

**M2. `along_spec` builds no edge on a spline, and the PR and the
closed row say it does.**
`crates/topo/src/boolean/fate.rs:1340`;
`work/germ/a-spline-carrier-has-no-run-back-at-the-one-reversal.md:56-57`.
Sure. DEMONSTRATED (the door), BY-INSPECTION (the arm).

The PR body's table says `along_spec` "runs a spline back where it
refused", and the closed GERM row says it does so with "its image in
the dropped face's chart derived from the carrier it is handed, as an
ellipse's already was". Neither is so (claim 3): the door derives no
image for a spline, so the arm now refuses with a less specific message
than the one this PR removed, and that would also be the refusal of a
spline run forward. The row is closed on the strength of that sentence.

What is owed is small, since the path is unreachable today: the two
sentences corrected, and an open row saying that a fate cut along a
spline edge has no description the door certifies, in either sense, so
that whoever lifts `SplineCrossingUnsettled` for an edge lying in a face
finds it. The disclosed "no test" is otherwise a deviation with no
schedule.

**M3. The trace names the wrong cut.**
`work/importgate/an-edge-refusal-reports-a-distance-that-follows-the-band.md:41-43`;
`crates/step-import/tests/wild.rs:126-127`. Sure. DEMONSTRATED.

The row says `#351` "ends on the plane of the two axes, which is a
first cut (`φ = 0`), so that cut stands in the band at every ε". The
cut at `φ = 0` decides on both sheets. The one that does not is the
seventeenth, `k = 16`, at `φ = π`: there one sheet's meeting reads
between −5.6e-16 m and +5.5e-16 m past the ball's sphere, at every ε_in
tried, and the other reads 8.26 mm clear. The mechanism the row gives
is right, and so is "a first cut"; only the angle is wrong. It matters
because the row's "Done when" will be tested against it.

### NOTE

**N1. `Curve3::reversed` drops a span memo.** `nurbs.rs:2229`,
`nurbs.rs:411`. Likely. BY-INSPECTION. A curve built by
`with_span_memo` comes back from `reversed` with none
(`from_validated_parts` sets it to `None`), as it did from
`reversed_column`. It is a cache, so no value moves. I did not look for
a caller that reverses a memoed curve in a hot loop.

**N2. Under the "unturned" fault the refusal names another row.** With
the reversal removed, the wedge refuses as "an edge across a marched
loop's start", citing
`a-marched-section-edge-across-its-loops-start-refuses-at-import.md`.
`params` (`build.rs:2771`) reads `t1 <= t0` as that one cause. A
carrier that runs against its edge for any other reason would be sent
to the wrong row. Unsure whether one can arise now that the reversal is
total. BY-INSPECTION.

**N3. The round trip works.** Both wedges export
(`step_export::step_string`) with the carrier's knots as they are, the
outside one's from −1 to 0, and re-import to the same volume and pad.
DEMONSTRATED. No test holds this; it would be a cheap row beside M1's.

## Spec deviations

Reported by the PR, and accepted:

- No volume against Open CASCADE for the third-party file, which still
  refuses. The row it now waits on is open and named.
- The trial change to `Sweeper::tiled` is not in the PR. Right: it
  serves every ruled pair.
- `Curve3::translated` keeps its `None` on a spline. Nothing here needs
  it, and no row is owed for an arm nobody has asked for.

Reported by the PR, and owing something:

- "No test cuts at such an edge" (`along_spec`): M2.
- `one_segment_loop` at 1e-12 "not known": now known, and not this
  PR's (claim 7).

Silent:

- The import test's two statements take one arm (M1).
- `PeriodicNurbs3::oriented` keeps a hand-written copy of the reversal
  (S1), which the PR's sweep section anticipates in general ("a net
  reversed by hand under another name would not match") and did not
  look for.

## Style

Questions exercised: Q1 (prose and data searches, and a second sweep
pattern over the PR's), Q2, Q3 (every assertion of both new tests), Q4
(who cited the `None`), Q5, Q6, Q7, Q8. The three that matter most are
S1, S3 and S5.

**S1 (Q1; matters). A third copy of the reversal stays in the same
crate.** `crates/geom/src/curves/periodic_nurbs.rs:595-604`. Sure.
`PeriodicNurbs3::oriented` builds
`NurbsCurve3::new(net.knot_values().negated(), control reversed, weights reversed)`
with its own `unreachable!`, which is `reversed_column`'s body word for
word. The PR moved that body into `geom` and removed the `geom-brep`
copy, and this one, forty lines from where `Curve3::reversed` now
cites `PeriodicNurbs3::reversed`, was left. The PR's sweep searched for
callers of `.reversed()` and for the name `reversed_column`; a search
for the data (`control().iter().rev()` beside `negated()`) finds it at
once. Class: a moved core whose other copies are found by name only. I
also looked at the three test files that reverse a net by hand
(`m8_4_intersection_iso.rs:1043, 1269`,
`a_seamless_spline_tube_reads_its_sense.rs:91`); those build a
different curve on purpose (the domain kept, or the knots kept) and are
not copies.

**S2 (Q1). Two spellings of "negate a knot" a few lines apart.**
`periodic_nurbs.rs:588` negates a break with `-k`, where
`KnotVector::negated` and `Knots::negated` write `0.0 - k` and say why
(a zero stays `+0.0`). `turn_breaks` on a flipped loop with a break at 0
returns `-0.0` where the oriented net's knot is `+0.0`. Unsure whether
any reader compares the two by bits. Not this PR's line, but the PR
makes `0 − k` the stated policy of the crate.

**S3 (Q3; matters). An assertion that cannot go red on its own.**
`…carried_on_it_run_back.rs:307`. Sure. `assert!(t0 < t1, "the edge
runs forward on its carrier")` holds for every body import returns:
`params` refuses `t1 <= t0`. It is the test's only statement about
sense, and the header promises "the arc's own sense". What would go red
for a carrier turned the wrong way is the carrier's point at `t0`
against the edge's start vertex.

**S4 (Q3). The test's closing assertion is weaker than its sentence.**
`…carried_on_it_run_back.rs:310-313`. Sure. "The fixture reaches the
reversal" is asserted as `contains(&true)` over two cases the prose
says differ. `[true, true]` satisfies it, and is what happens (M1). The
shape that hides it: assertions inside a `map` whose return value is a
flag checked afterwards.

**S5 (Q5; matters). The header states a cause nobody ran.**
`…carried_on_it_run_back.rs:5-9`. Sure. "Import marches in a sense of
its own … Which statement that is follows from the march" reads as an
observation and is a guess; printing the two domains shows it false.
The same sentence went into the PR body ("its section arc printed each
way"). Class: a test header that explains why its cases differ, written
without looking at whether they do. I would look at the other
"…in either sense/order" rows in `step-import/tests` for the same.

**S6 (Q1). A second STEP text builder.** `…carried_on_it_run_back.rs:27-82`
and `a_wide_hole_reaches_each_pole_however_its_edges_split.rs:35-70`
each define `point`, `vertex`, `frame` and `face` over a `Vec<String>`
of entities, and `an_off_iso_line_on_a_spline_wall_imports_its_general_row.rs:71`
has a third `face`. `tests/common/mod.rs` has none. Likely worth one
home now that there are three; the trailer (units, context, product) is
forty lines in each.

**S7 (Q7). An irrefutable `let` in a let-chain.**
`crates/topo/src/shell.rs:3744`. Sure. `&& let reversed =
forward.reversed()` is what is left of `&& let Some(reversed) = …`. It
compiles and clippy passes it; I would bind it before the `if`.

**S8 (Q7). `reversed` re-indexes the weights through a general door.**
`nurbs.rs:2232-2234`. Unsure. `self.weights.selected((0..n).rev())`
with an `unwrap_or_else(unreachable!)` beside `self.knots.negated()`:
one part has a named total reversal and the other borrows a fallible
permutation. `NurbsSurface::reversed_u` presumably does the same.

**S9 (Q7). The curve reverses in three dimensions only.**
`nurbs.rs:2212-2227`. Unsure. `reversed` sits in `impl NurbsCurve3`, outside
the macro that writes both curve types, so `NurbsCurve2` has none. I
found no hand reversal of a 2-D net, so nothing asks for it yet.

**S10 (Q2). "Total, and no arm rounds."** `curves.rs:1661-1662`.
Unsure. The doc now promises exactness for every arm in four words. The
spline arm is shown here and the conic arms have bit-equality rows
(`conic.rs:3221`, `3593`); I did not find one for the spiric arm
(`T::zero() - offset` and two negated vectors, which should not round).

**S11 (Q4). Who cited the old `None`.** Sure. I searched the sources,
the crate READMEs and DESIGN.md for prose that relied on "a spline does
not reverse": none is left. `geom_brep::reversed_column` survives only
in closed rows, logs and `DESIGN-FORK-LOG.md`, which are history.
Nothing to fix; recorded so the read shows.

**S12 (Q6). A measurement in a tracker row that nothing takes again.**
`work/importgate/an-edge-refusal-…-the-band.md:46-54`. Likely. The
"Checked" paragraph reports an experiment that is in no branch. I could
rebuild half of it from the prose (claim 6), which speaks well of the
prose; the other half needs a file that is not committed. The row would
be cheaper to act on with the experiment's diff attached.

**S13 (Q1, data). One refusal string pinned in two files.**
`tests/wild.rs:130` and `tests/tier_gate.rs:991` both hold
`"entity #351: the distance"`, and this PR had to change both. The
pattern is older than the PR (every wild refusal is pinned twice).
Likely worth one table.

**S14 (Q8). The pin is on the part of the message the row calls
wrong.** `tests/wild.rs:130`. Unsure. `"entity #351: the distance"`
pins the words "the distance", which the open row says the reading is
not. When that row is fixed this pin must change, which is the right
direction; I would have pinned `"entity #351:"` and let the row own the
rest.

## Ratings

- **Idiom and structure: 4.** The reversal has one home in the right
  crate, the return type says it is total, and six callers lost dead
  arms; one copy was left behind in the same crate (S1).
- **Test quality: 3.** The geom row goes red for all four faults
  planted in the reversal. The import test is a good fixture (a body
  written by the test, a volume from a separate integral) whose two
  cases are one case, and whose sense assertion cannot fail (M1, S3).
- **Doc and comment honesty: 3.** The PR body is careful about what was
  not run and what is not known, and the tracker trace is nearly all
  reproducible. Two sentences state as observed what was not looked at
  (S5, M3), and one says an edge is built where the door refuses it (M2).
