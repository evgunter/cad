# Delta review of PR 8362 `embed/joint-lift` at `42a1aecdf4`

**Verdict: NOT-MERGEABLE-AS-IS.** Two things: the hosted clippy gate is red on this head at a line the fix pass added, and the unit's rewritten centre (`Lift::joints`, `Lift::runs`, `JointKind`, `JointWhole`, `LiftJoints`, `Lift::surface`) has no production reader at all. Everything else is MINOR or better; the fix pass closed almost all of my first report.

Probe branch: `origin/embed/joint-lift-review-a83f5a-delta` (`0d117715c2`), started beside the old one from the new head. Mutants by `REVIEW_MUTANT=<id>` (`topo::review_mutant`), probes `review_probe_*`. "Head" below is that branch with no mutant on.

## MAJOR

**M1. The lint gate is red on the frozen head at `lift.rs:606-609`** (code; DEMONSTRATED by hosted run 47666530504, job `lint (fmt, clippy, gates)`). `error: used expect() on an Option value`, `-D clippy::expect-used`: the `.expect("a lift read or decided on a chart…")` in `Lift::joints`. The PR body lists clippy as "pending locally". It is also a real panic path, by inspection: `Lift::read` of a loop with an `Empty` boundary on a pending chart returns an empty lift with `surface: None`, and `joints` panics on it where the doc names only a suite's stated lift. (`mesh budget meter + certificate falsifier` is red too, exit 101; I did not find its cause.)

**M2. Claim 6 is falsified: nothing the unit adds to the lift has a production reader** (contract or API; BY-INSPECTION, grep over `crates`, `demos`, `tools`, `benches`). Callers of `Lift::joints`, `Lift::runs`, `LiftJoints::as_slice`, and readers of `JointKind`, `JointWhole` and `Lift::surface`: `joint_kind_rows.rs` and the sweep pin file only. `runs` had one production reader on main and at the first head (`trim_rectangle`); the fix pass took it away, so F2's fix is F1's defect at the size of the whole centre. The unit's row says "no reader of the kinds lands here"; the PR body does not. The brief's "Not taken" covered three kinds, not `runs`, `joints`, `LiftJoints` and the `surface` field. The only production effect of the PR on the head is `pcurve_entry`'s harmonic arm. Yours to rule; I am reporting it at the weight claim 6 gives it.

## MINOR

**m1. Two mutants of mine survive** (claim 8; test gap; DEMONSTRATED over the 89 rows of the filter below).
- c2, `joints` reads the face's stored chart in place of the lift's own surface: green. No row asks `joints` of a lift decided on another surface, so E3's field is pinned by nothing.
- c4, the structural shortcut widened back to every chart with no singular points (E4 undone): green. No row has a spline chart with no collapsed side whose `u` reach is under or in the band.

**m2. The `SKIPPED` arm is not a loud skip, and I could not reproduce its refusal** (claim 9; test). It is a bare `println!`, which nextest hides on a pass; it takes any `Err` whose text contains `pcurve_envelope` at ε < 1e-11; `filleted_arc_disc`'s doc does not document that refusal. At `CAD_TOLERANCE_EPS=1e-12` here all four poses built at both scalars and no `SKIPPED` line printed (1e-6 green too), so the arm is unexercised on this box.

**m3. Stale sentences left by the pass** (claims 1, 10; doc).
- SELECT filing line 24: "the plain constant zero, certified at `Interval`". The certified zero is gone; this is its one residue.
- `held-runs-doc-…` (closed with this PR), lines 47-50: names `Lift::joint` and `Lift::singular_joints`, neither of which exists on the head.
- `two-definitions-…` line 51: "the one verdict that turned"; its later section says two.
- The unit's row: "What else moved: nothing measured … each against main", while the PR body says those measures are still running.
- `JointWhole::point` (`lift.rs:372`): "a reader at `f64` that asks no incidence reads `joint_point`". `joint_defect` reads it at every scalar.
- `Lift::joints` "# Panics": omits the empty lift on a pending chart (M1).
- The mutant table has eleven rows where your brief says twelve; by my definition of a1 (both ways shown and different read `InRun`) `a_way_not_shown…` stays green, so the table's a1 must be wider than its name.

**m4. Two conventions for a joint's point stand side by side** (claim 2; contract; BY-INSPECTION). `JointWhole::point` is the meet only at `Corner`; `Lift::joint_point`, whose doc still says "the convention, stated once for every reader", is the meet wherever a row meets a column, the singular set included. Every production reader is on `joint_point`. Inside `joints_on` the `Corner` arm asks `corner()` again, with a dead `map_or(entering, …)` fallback.

## NOTE
- n1. `LiftJoints` derives `Clone`; `joints(body, band)` takes any body. Neither is reachable.
- n2. PCERT's filing names `runs` as what differs at the symbolic scalar. The production difference is `chart_region`'s corner and `joint_point`.
- n3. PR body: sweep's two default-ε reds and seven at 1e-12 are still unnamed (item I).
- n4. `Lift::read` and `Lift::decided` now clone the surface on every call, for a field nothing in production reads (an `Arc` for a net, a small copy otherwise).

## Claims
1. **Held, one residue** (m3). `geom-core` and `geom-brep` have no diff from main. The SCALAR filing names every reader I know plus `clearance::monotone_axes`, carries the witness and the deleted pin, and P3 / M / `design: true` read right. Its sentence on the dual is muddled: the fact is that `Dual::plain_constant` reads the derivative's zero by bounds.
2. **Held in code, with M1 and m4.** One maker; the test door is `cfg(test)` and `pub(crate)`, so non-test code cannot reach it. Point follows kind at both scalars (e1 and c3 red). "Once" is once per `joints` call; nothing caches it on the lift. E4 by construction is true by reading: a plane, cylinder or ring torus has no singular point and no spline chart, where `singular_at` answers `Off`; every other chart calls it. Unpinned (m1).
3. **Demonstrated, unreachable.** `b.runs(&a.joints)` for two three-row lifts answers `[(V, [row 0, column 1]), (V, [row 2])]`: a run on axis V holding a column, no panic. No production code calls `runs`, so the length is enough for the readers that exist, of which there are none.
4. **Vacuous today.** Readers of `runs` and of kinds on the head: none outside tests. The scalar difference and the one-row `InRun` decide nothing.
5. **Held.** The head's order equals main's on 4000 random stated loops (1 to 9 rows, both axes, three values), on all 89 filter rows, and on 516 real calls in 171 sweep volume/quad/loft rows (closure inside a side, `n=6 start=5`, and the collapsed triangle included); an assert inside `trim_rectangle` compared them. `rectangle_patch`, `joint_defect` and the test module have no diff. Left over: a bare `{ … }` block at `quad_lane.rs:1520`, and a doc clause saying what the function does not read. `runs` and `trim_rectangle` do disagree on a side that doubles back (two runs against one side, then a refusal); no reader sees both.
6. **Falsified** (M2).
7. **Held, re-taken.** Head: `PositiveArea` on both faces at 0, 5, 6 and 10 periods. Under a7 the row is red. It asserts the twin's own readings are `PositiveArea` first, so two wrong readings cannot agree their way through.
8. Re-run by definition: a1, a2, a7, b1, b2, b3, e1 all red on their named rows (a1 with the caveat in m3). `5c36ec0741` changed the fixture only (the row now enters at `u = 1.5`, off the column's `u = 1`), not the assertion: the row pins the property. Mine: c1 (closure kind read from the row before the last) red on four rows; c3 (`point` takes the arriving value at `Singular`) red on `a_singular_joints_point_is_the_entering_value`; c2 and c4 survive (m1).
9. **Held except m2.** The sweep row's identities are gone; what is left goes red under a5, a2, b2 and c1. `quad_lane`'s tests and `an_iso_image_holds_its_line.rs` are main's.
10. See m3. Docs on `JointKind`, `HeldRun`, `runs`, `trim_rectangle` and the pole-slit row read true. The population section says what the probe missed. SELECT's P3 is argued in the row.
11. **Held where compared.** Self-overlap verdicts on all 22 faces of four bodies (disc as built, turned, mirrored; octant) are identical with the harmonic arm on and off: 12 `PositiveArea`, 10 typed refusals. Topo fast set green on head, 4757 rows. `trim_rectangle`'s order is main's (claim 5), and the rest of the volume path has no diff. Not compared: vertex coordinates or volume bounds against a main build.

## Claim 12: my first report

| Finding | Now |
|---|---|
| m1 two verdicts | Fixed; one stale sentence (m3) |
| m2 b1 / b3 | Fixed, rows red under each |
| m2 b5 / b6 | Gone with the enclosure and the certified zero |
| m3 dual, m4 class | Removed and filed on SCALAR |
| m5 shortcut | Fixed by construction; unpinned (c4) |
| m6 symbolic scalar | Filed on PCERT (n2) |
| m7 "only constructor" | Corrected in body and rows |
| m8 six sentences | Fixed or gone; one new false one (`JointWhole::point`, m3) |
| n1 inert breaks | Fixed by removing the reader, which left `runs` with none (M2) |
| n2 dropped payload | Gone with the refusal |
| n4 unnamed reds | Not fixed (n3) |
| S1 third "certified" | Gone |
| S2 two corner decisions | Fixed in part (m4) |
| S3 two `Joint`s | Renamed; see S1 below |
| S4 no reader | Enclosure gone; kinds not taken; now wider (M2) |
| S6, S7, S8, S11, S12 | Fixed (S11 with m2) |
| S9 kind decided twice | Fixed |
| S10 wrong chart | Fixed by the `surface` field; unpinned (c2) |
| S13, S14 | Reasons and seams added |

## Style
Exercised: Q1, Q3, Q4, Q5, Q6, Q7, Q8 (`lift.rs` diff and its accessors read whole; both test files whole). Q2 by reading.

- **S1** `lift.rs:341`, `crates/profile/src/path/open.rs:72`. `topo::pcurves::JointKind` beside the facade's public `profile::JointKind`, each with a `Corner`. The rename fixed `Joint` and left this. *sure*
- **S2** `quad_lane.rs:1486-1505` against `lift.rs:540`. `trim_rectangle` now holds a private copy of main's `Lift::runs` (group by axis, rotate the closure), while `Lift::runs` means something else and is read by nothing. Two run groupings; the one production reads is the private one. *sure*
- **S3** `lift.rs` accessors. `corner`, `joint_point`, `exit_point`, `stored_corners` all stay and carry every reader: `joint_point` (`chart_region`, `spline_trim`, `spline_known`, `clearance`, `quad_lane`), `exit_point` (`spline_trim`, `spline_known`, `clearance`, `trimmed_face`), `stored_corners` (`replace_face`). `joints` overlaps `joint_point` and `entry_exit_points` and carries none. *sure*
- **S4** `quad_lane.rs:1445-1448`, `:1486-1491`. A doc clause and a comment argue for the fix ("this reader's own… so it does not read `Lift::runs`"). *likely*
- **S5** `joint_kind_rows.rs:67`. `off` is `pub(crate)` with no user outside the file. *sure*
- **S6** `joint_kind_rows.rs`. Each of the first four rows builds its lift, then `off(&lift)` twice; `a_one_row_closed_loop_is_one_run` and the pole row restate what `two_meridians…` and the sweep octant row already hold. *likely*
- **S7** `the_lift_reads_one_held_line.rs`. The four posed discs are built three times across the file's rows (twice in the meet row, once in the foot row); nextest pays each. *likely*
- **S8** `lift.rs:441`. A field added to every lift for one method no production path calls. *sure*
- **S9** `lift.rs:377-381` `Reverses` still names a way not shown. *unsure*

## Rubric
- Idiom and structure: 3. The joint record is tidy and unforgeable, but it is unread, and the reader it displaced kept a private copy of the old grouping.
- Test quality: 4. Every tabled mutant bites, the identities are gone; two of mine survive and one skip is quiet.
- Doc and comment honesty: 3. The unit's row is candid about the missing reader; four rows and two doc sentences are stale.

## Mutants and filter
`(test(joint_kind_rows) | test(an_iso_image_holds_its_line) | test(a_body_stated_periods_off_reads_downstream) | test(the_lift_reads_one_held_line) | test(r2_flush_cylinder_seat) | test(trim_rectangle_rows) | test(/^chart_region::tests/)) & not test(review_probe_)`, `--profile ci --ignore-default-filter`: 89 rows, green with none.
- a1 both ways shown and different read `InRun`; a2 `kind` skips the incidence; a7 `pcurve_entry`'s harmonic arm off; b1 an unshown way reads `InRun`; b2 `joints` takes the structural-off path on every chart; b3 `own` skips its assert; e1 any kind takes `corner()`'s meet.
- c1 `kind(0)` on a lift of three or more rows reads the row before the last; c2 and c4 as in m1; c3 as in claim 8.

## Executed against read
Executed: one gate-profile build of the probe branch; 11 mutants over 89 rows; three probes (foreign joints, 4000 random loops, pole-slit); the self-overlap diff on four bodies; the sweep pins at 1e-6 and 1e-12; 171 sweep rows with the order assert; topo fast set. Read only: the hosted run's lint log, the rows, the PR body, the fix brief. Not run: a main build, the tour, sweep's injectivity suite, the other fast sets.
Wall-clock: about 30 minutes (15:27 to 15:56 UTC). Tokens: my harness does not show them.
