# Review of PR 10480: `ellipse_to`

A [second read](#second-read), at `eb1a1345e5`, and a [last check](#last-check), at `fe28e1c1cf`, are at the end. The last check's verdict is the one that stands, for the three places it reads.

Frozen head `8355b69054`. The diff read is `05516d44d..8355b69054`, all of it.

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 7 MINOR, 6 NOTE.

The leg drawn is the one its data say, on every scalar and at every ε that I tried, and a saved document comes back the same. What broke is at the edges: the off-ellipse reading, the refusal texts, and the lever used after a bound direction. No finding draws a wrong shape from right data without saying so. M2 comes nearest: it accepts wrong data, but only on an ellipse whose sharp end is finer than the tolerance.

"Semi-axes a × b" below are in metres. The probes are on this branch, and are named where used.

## Findings

### MINOR

**M1. After a short leg, the two refusals send the author in a circle.** DEMONSTRATED. `crates/profile/src/path.rs:7144` (`departure_check`), against `path.rs:4795` (`junction_check`).
A bare leg's junction is read over the lesser of the two legs' arms. A leg after `.tangent()` is read over its own arm alone.
- Input: a wall of 1e-2 or 1e-3 m, then a head whose arm is 1 m, tilted off the wall by 2 to 50ε over that arm.
- Bare `ellipse_to` refuses `JunctionTurnWithinTolerance`: "if smooth, declare it: .tangent()".
- `.tangent().ellipse_to` then refuses `DepartureOffDirection` (or escalates in the band): "leave the direction out".
- A stored table with that joint is smooth to validation, and its lift is `ReplayRefused`.

PATHS-DESIGN §2 (`docs/PATHS-DESIGN.md:100-105`) words the lever as the leg's own arm, so the code follows the ratified text. The doc comment does not hold: `path.rs:7140` says that this is `seam_arrival_check`'s reading at the other end, and that one takes the lesser arm (`path.rs:4961`). Probe `d5_departures`.

**M2. On a very sharp ellipse, `p` is accepted further off than the tolerance.** DEMONSTRATED. `crates/profile/src/path/ellipse.rs:255` (`off_ellipse`).
The reading is first order, and outside the curve it is at most the distance. It fails where the sharp end's radius of curvature, b²/a, is at or under ε.

| ε | semi-axes | farthest `p` accepted | then |
|---|---|---|---|
| 1e-6 | 0.1 × 1e-4 | 5ε | the stored arc lands 9.5e-6 m from `p` |
| 1e-6 | 1 × 1e-4 | 30ε | closing escalates |
| 1e-9 | 0.1 × 1e-6 | 32ε | past the band, where a refusal is due |
| 1e-9 | 0.01 × 1e-7 | 300ε | closing refuses `ArcMissesAuthoredPoint` |

At 1000:1 and 1 m, at ε 1e-9, the farthest accepted is 0.99ε, so the brief's own case is sound. Probe `d5_accepted_ends_by_slenderness`.

**M3. `StretchEndOffEllipse` says a wrong distance.** DEMONSTRATED. Same function; the text is at `path.rs:2892`.
The verdict is right, and the number is presented as how far the end stands off in metres. The error is worst for ends inside the ellipse.

| ellipse | end | said | true |
|---|---|---|---|
| 1000 × 1 | (500, 0) | −500 m | 0.866 m |
| 1000 × 1 | (999, 0) | −1 m | 0.0447 m |
| 2 × 1 | (1, 0) | −1 m | 0.816 m |
| 1000 × 1 | (1000, 0.01) | 0.00498 m | 0.00812 m |

Probe `d5_end_off_the_ellipse`.

**M4. A small positive factor is called "not positive", and a good ellipse is refused from one of its ends.** DEMONSTRATED. `ellipse.rs:206`; the text is at `path.rs:2878`.
The gate reads `reach * factor`, a length, against ε. So `factor = 1e-10` refuses with "a circle stretched by 1e-10 is no ellipse: the factor is not positive. Recourse: … a positive number".
It also reaches a sensible ellipse. At ε 1e-6, semi-axes 1 mm (x) × 1 m (y):
- `factor` 0.001 along x, from (0.001, 0): refuses with that text;
- the same leg from (0, 1): draws;
- the same ellipse named along y with `factor` 1000, from (0.001, 0): draws;
- its reversed loop's lift is `ReplayRefused`.

At ε 1e-9 all of these draw. The PR's table says only "`factor` is 0 or less". Probes `d5_messages_and_recourses` and `d5_follow_ups`.

**M5. `JunctionCusp`'s recourse is wrong after a bound direction.** DEMONSTRATED. `path.rs:7167-7172`, text at `path.rs:2567`.
The kind is reused for a leg that departs in reverse of the bound direction, and the text was written for an undeclared cusp.
- `.cusp()` and then a smooth leg says "an undeclared cusp … declare a cusp (`cusp`)", which the author has just done.
- `.toward(0, -1)` at the entry says "reverses onto the incoming direction", and there is none, nor can `.cusp()` be written there.
- After `.turn` or `.angle`, `.cusp()` does not in general draw that leg.

The PR's table gives `.cusp()` as the way out in all of these.

**M6. The lift reports a defect in itself for reversed ellipse loops far from the origin.** DEMONSTRATED. `crates/profile/src/lift.rs:248,753`.
The lift says `Mismatch`, "the lifted program replayed to a DIFFERENT loop". The cause is rounding grown by 1/factor past `VALUE_EQUAL_ABS` (1e-12). Of the reversed loops that were tried:

| factor | 10 m | 100 m | 1 km |
|---|---|---|---|
| 0.01 | 1/915 | 54/915 | 499/915 |
| 0.1 | 0/962 | 0/962 | 51/962 |
| 0.5 | 0/975 | 0/975 | 1/975 |

A circle's arc gave none at any distance. Forward loops all lifted. Probe `d5_reversed_far_lift`.

**M7. No test holds the levers or the read-back for an ellipse.** DEMONSTRATED, by mutants. Six real changes leave `profile`'s suite green (table under claim 12): the lever at the leg's end, at an interior junction and at the seam can each be read at the wrong end, a cusp off an ellipse can be refused, and the read-back can be skipped or its levelling dropped. Between the ends of a 2:1 ellipse the lever differs, so these are not equivalent. The tests assert `margin` and `arm` for the departure alone.

### NOTE

**N1. `StretchNearCircle` after `.tangent()` names a verb that is not admitted there.** DEMONSTRATED. It says to write `arc_to`, which a tangent tip does not take. From the point, `arc_to(Center)` refuses `JunctionTurnWithinTolerance`. `.tangent().tangent_arc_to(p)` works. PR 10422's follow-up removes the refusal.

**N2. `StretchAlongNotUnit` can contradict itself.** DEMONSTRATED. `path.rs:2870`: "the stretch direction (1.00000004, 0) has length 1, and names a direction only at length 1".

**N3. A centre on an endpoint refuses in a circle's words, with no recourse.** DEMONSTRATED. `path.rs:2864`: "the carrier has no radius, so the winding selects nothing". The case is missing from the PR's refusal table.

**N4. A corner bound at 10.5ε, with a leg 0.9ε off it, passes the door and escalates at validation.** DEMONSTRATED (`d5_a_corner_accepted_in_validations_band`). The drawn turn is 9.6ε. `line_to` can meet the same, so this is a class and not new here.

**N5. Six places still say that an open path is a chain of line and arc legs.** BY-INSPECTION. `crates/editor-core/src/node.rs:1651`, `crates/editor-core/src/var.rs:81`, `crates/pncad-py/src/py/doc.rs:3002`, `crates/pncad-py/src/py/path.rs:304`, `crates/pncad-py/pncad.pyi:2352`, `docs/DESIGN.md:1361`. The last is ratified text. An open path with an ellipse leg does evaluate (`d5_saves_and_loads`).

**N6. The PR's text on the viewer row says more than the code comment.** DEMONSTRATED that the row is good for what it covers. After level, 3-4-5, 30° and arbitrary directions, and after `.tangent()`, `.toward`, `.turn` and `.cusp`, the placed row draws. The body says that the leg is "one that leaves along it", and the comment says only where its end stands square to it.

## The claims

1. **The leg drawn is what the data say: HELD.** Against an oracle of my own: 20,000 random legs at each centre distance (0, 10 m, 1 km, 100 km), factor 0.01 to 100, both windings, sweeps 1e-4 to nearly 2π, at ε 1e-6, 1e-9 and 1e-12. Ends, points between, sense, sweep, semi-axes and headings agree. At ε 1e-9 the worst point is off by 4e-12 m near the origin and 1.4e-9 m at 100 km. 400 legs on each of `f64`, `Interval`, `Sym<f64>` and `Sym<Interval>`: no oracle value fell outside an enclosure. At ε 1e-12 and 100 km most legs refuse or escalate, which is the scene's resolution.
2. **`p` is checked in metres and never moved: BROKEN in part.** Never moved: held, to the bit. In metres: right at both ends and obliquely for 2:1, 1000:1 and 1:1000 at 1 m (0.99ε draws, 1.01 to 9ε escalates, 11ε refuses). M2 and M3 are where it fails.
3. **A bound direction is checked as validation reads it: BROKEN in part.** A joint accepted as smooth is smooth to validation. The converse fails (M1). With legs of ordinary length, 0.5ε is accepted, 2ε escalates and 11ε refuses. The two use one function, with different arms.
4. **The other verbs are untouched: held.** BY-INSPECTION for the refactors of `arc_to_point`, `arc_to_start` and `branch_reading`. Their tests pass, and the diff changes no golden of theirs.
5. **Every refusal is true and its way out works: BROKEN.** M3, M4, M5, N1, N2, N3. The rest that I drove read well: a zero, NaN, infinite or huge factor, `along` to two digits, `p` off, `p` on the tip, one leg closing on itself.
6. **The lift: BROKEN in part.** Forward loops of four shapes lift, most of them bit-identical. A whole ellipse is refused by name. M6 and M1's stored joint are the failures.
7. **A saved document comes back the same: held.** A parameter on each of `factor`, `c.x`, `c.y`, `p.x` and `along.x`, and the winding, each changes the answer, and a warm memo gives what a cold one does. Save, load and save give the same text, for both windings, as an open path and as a profile. `Interval` evaluates the open path (`review_d5_ellipse.rs`).
8. **The shapes in the table draw: held.** The PR's rows pass. My random legs cover the chord, the close, the smooth joint in and the two halves with other numbers. I did not redraw the bud or the vessels with numbers of my own.
9. **No site was missed: held, with N5.** My sweep was multi-line, over the arms of `ArcTo`, `TangentArcTo` and `Arc(`, the helpers that answer for a kind, and the users of `.arc()`. `closing_row` (`crates/viewer/src/pane/profile.rs:1355`) leaves the verb out, as it does `ArcTo`. I did not type into the viewer's five fields myself. The existing tests for them pass.
10. **The walk fault has no sibling: held.** BY-INSPECTION: `cusps_leave_on_arcs`, `retrim_first`, `first_leg_arm`, `carrier_form` and each user of `Leaving::arc`.
11. **Python's types and the stub agree: held.** `review/probe_ellipse.py` drives 28 calls from the three states, wrong types included. Each returns the class that the stub gives, or a `PathError` with its own variant. `test_ty` passes with `ty`. The texts of M4, M5 and N3 are the same from Python.
12. **The rows can go red: BROKEN in part (M7).** `review/mutants.py`, over `profile`'s `--lib` and `--test all`, ε 1e-9:

| mutant | tests that fail |
|---|---|
| winding flipped / ignored | 35 / 25 |
| pull-back multiplies | 42 |
| semi-axes swapped | 37 |
| off-length left unstretched / halved | 2 / 1 |
| lift drops `.tangent()` / inverts the factor | 2 / 2 |
| departure not checked | 3 |
| departure lever is the chord / the end's | 1 / 1 |
| the walk takes an ellipse for a circle | 1 |
| **the end's lever read at the start** | **0** |
| **an interior junction's lever read at the wrong end** | **0** |
| **the seam's lever read at the wrong end** | **0** |
| **a cusp off an ellipse refused** | **0** (`ellipse, cusp, line` draws today) |
| **the read-back never runs** | **0** |
| **the read-back's level dropped** | **0** |
| the branch read in the other sense | 0 (equivalent unless the sweep's sign is already wrong) |

13. **The departures listed are sound: held, with omissions.** See below.

## Spec deviations

The PR's list matches the diff, and I found nothing in it to object to. Not listed: the `DegenerateArcCenter` refusal (N3), and a small positive factor refusing as not positive (M4).

## Rubric

1 is poor and 5 is excellent.

- **Idiom and structure: 4.** The leg is one lowering, with the check of a bound direction written for any leg. Marked down for the near-copies under Style.
- **Test quality: 3.** The geometry goes red at once under mutants, and no test holds the levers or the read-back (M7).
- **Honesty of docs and comments: 4.** The PR body says plainly what does not work and what was not run. `departure_check`'s claim of sameness is false (M1).

## Style

Questions exercised: Q1 to Q8. S1, S2 and S5 matter most.

**S1. Two measures of how far a point is off an ellipse.** `crates/profile/src/path/ellipse.rs:255`, `crates/geom-core/src/arc/ellipse.rs:130`. `off_ellipse` is `Ellipse2::off_carrier` in other variables. The PR says so, and will switch when PR 10355 lands. The geom-core doc says that the reading is first order and at most the distance outside. The new one does not, and M2 and M3 come from that. Taking PR 10355's function will not remove them if it reads the same. Confidence: sure.

**S2. Two types named `Curved` in one crate, among near-parallel enums.** `path.rs:3542` (private), `path/prefix.rs:86` (public), beside `Leaving` (`path.rs:3487`), two enums named `Drawn` (`path.rs:3533`, `prefix.rs:43`) and a local `Set` (`path.rs:3996`). Each says "line, arc or ellipse" with a slightly different payload. The next curve kind has to be added to every one. Confidence: sure that they are parallel, likely that they could be fewer.

**S3. The rule for a leg that closes on its own start is written twice.** `path/order.rs:47,189`: `EllipseClosesOnItsEntry` and `a_closing_ellipse_leaves_its_entry` repeat the arc's pair with another refusal. Confidence: likely.

**S4. "close before the entry position is bound" is spelled six times.** `path.rs:6825, 7027, 7107, 7225, 7513, 7609`. This PR adds `entry_target` (7105), the home for it, and leaves the other five. `start_target` (7366) and `ellipse_start_target` (7099) differ in one call and have near-identical names. Confidence: likely.

**S5. `a_bound_direction_is_checked` opens on another subject.** `crates/profile/tests/ellipse_to.rs:611`. Its first assertion is a centre placed on its own end, refused as `DegenerateArcCenter`. That is decided before any direction is read, so it says nothing about the name. Confidence: sure.

**S6. `the_near_circle_recourse_draws` does not follow the recourse.** `ellipse_to.rs:1115`. It draws a `Center` arc from a bare point, and checks that the gate's lever contains the word `arc_to`. It never makes the refusal, and never tries the tangent tip, where the recourse fails (N1). Confidence: sure.

**S7. Five new gates are listed as `NO_FIXTURE`.** `crates/profile/tests/gate_kinds_followed.rs:511-515`. The register exists to follow what each gate's recourse leads to, and M4 and N1 are what it would have shown. Confidence: likely.

**S8. `Leg::length` returning `Option` is answered with `.expect("a line or an arc")`.** `crates/editor-core/tests/r1_dual_probes.rs:258`, `r2_m10_di_probes.rs:354`, `a_path_node.rs:72`, `fixture/value_channel.rs:360`. `value_channel.rs` is a shared fixture, and will panic on the first document with an ellipse leg. Confidence: likely.

**S9. Names that still say "arc" now return ellipses.** `prefix::Drawn::arcs`, `leaving_arcs`, and the viewer's `StandIn::arcs`, whose doc says "every arc and ellipse arc". A reader who takes `arcs` for circles' arcs is wrong now. Confidence: unsure.

**S10. The unit's row is out of date.** `work/ovoid/ellipse-to-draws-the-stretched-circle-from-a-point-tip.md:5,78-95`. It is still `parked`, says that a tangent joint into an ellipse cannot be written, and lists `.tangent().ellipse_to(..)` as something Ev may want. The PR body discloses the same of the other row, and not of this one. Confidence: likely.

## What I executed, and what I did not

Run on the frozen head, all passing:
- `profile`'s integration suite at ε 1e-6, 1e-9 and 1e-12 (825 tests and 1 ignored at each), and its lib tests (94) at ε 1e-9;
- 105 `editor-core` tests: the wire, persistence, path node, step editing and refusal text rows;
- 211 `viewer` lib tests: `sketch`, `forms`, `widgets`, `drafts` and `pane::profile`, with `app`;
- 191 Python tests: `test_paths`, `test_stubs`, `test_binding_census`, `test_path_sweep`, `test_ty`, `test_document`, `test_traced_profile`, `test_hashability`, `test_role_names`;
- `scripts/work.py lint`;
- 20 mutants, and my probes: `crates/profile/tests/review_d5.rs`, `crates/editor-core/tests/review_d5_ellipse.rs`, `d5_an_ellipse_row_after_an_oblique_direction` in `crates/viewer/src/sketch.rs`, and `review/probe_ellipse.py`. The probes mostly print, so they are a record and not tests to keep.

Not run: the rest of the `editor-core`, `viewer` and Python suites, the slow set, doctests, clippy, the gates and the wasm build. I did not open the viewer's window.

---

# Second read

Head `eb1a1345e50b0ae822ae2d5aaa59f69a6dd70f46`. Read: the PR body, all of the lines in `crates/profile` that changed since `8355b69054` other than by the merge of `3851567ec5`, and the docs and rows that changed with them. No one has commented on the PR.

**Verdict: NOT-MERGEABLE-AS-IS**, for one sentence of a ratified page. 1 MAJOR, 1 MINOR, 5 NOTE new. The code is sound: M1 to M5 and M7 are fixed, and M6 is fixed with a hole.

## Findings

### MAJOR

**R1. The fix writes into a ratified page the rule that the page says is to go.** BY-INSPECTION. `docs/PATHS-DESIGN.md:106-114` at the head.
The PR replaces "levered by the arc's own arm" with "**A joint has one reading, over the lesser of its two legs' arms**". Ev merged PR 8631 after being asked to sign the page off, and it decides the opposite in three places:
- §4 item 1 (`:455-459` at the head, and the PR leaves it as it is): "The margin is `sin φ · arm`, with the arm of the first piece that the step draws".
- The page's own *Not yet* table, first row (`:14` on main): "A joint's arm is the lesser of its two legs" is there as **what the code does today**, against the rule "the arms of §4".
- The body of PR 8631, "Levers": "No earlier leg's arm is stored and no check is deferred." The row that builds it (`work/repeat/the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to.md:28,41`) deletes `Incoming::arm`, which `departs()` now reads.

So the page would say both, and the new sentence is the bold one. The PR body calls it a re-wording resting on two precedents, `crates/profile/README.md` and `seam_arrival_check`. Both describe today's code, which is what the table says is to change. It mentions neither §4 nor the table.
CLAUDE.md makes a change to what a ratified clause decides wait for Ev, and this is one. The code needs no such wait: it does what every other joint in the walk does today, and what validation does.
There is a real question under it. Validation reads the lesser arm (`crates/profile/README.md`, "Profile tangency"), so a walk that reads the leaving leg's arm alone brings M1 back at every joint, and not only at this verb's.

### MINOR

**R2. Two ellipses that differ pass as one in the lift, where the arc's ends are close together.** DEMONSTRATED. `crates/profile/src/lift.rs`, `ellipse_values`; probe `d5s_differing_ellipses_that_lift_equal`.
The doc says that the ratio, the way round and the end fix the size: "one ellipse of that shape passes through that point". The end compared is `landing(from)`, which is `from` plus the arc's displacement. It is not a point of the stored ellipse. So an error in the size shows only in proportion to the chord.
- Input at ε 1e-9: a table with semi-axes 0.01 × 1 m, its start 0.9ε off the axis end, going round to 1e-5 of the size short of a whole turn. It passes validation up to the unbuilt pair.
- The lift draws an ellipse whose long semi-axis is 90ε longer, and answers `ValueEqual`.
- The same table with a gap of 0.1 is a `Mismatch`.
- 0.1 × 1 m does the same, at 9ε, from a gap of 1e-3 down to 1e-7.

`worst_abs` does carry the 9e-8 m, so a reader of that number sees it. The unit test `an_ellipse_arc_compares_by_its_size_and_its_sweep` tries the size on a quarter only, where it shows.

### NOTE

**R3. On an ellipse sharper than ε, good ends are now refused.** DEMONSTRATED. `d5s_ends`. The foot is one step, and past a radius of curvature b²/a of about ε it lands beside the true foot. Of the ends that stand within 0.9ε:

| ε | semi-axes | refused or escalated | the nearest of them |
|---|---|---|---|
| 1e-6 | 0.1 × 1e-4 | 169 of 1465 | 0.33ε |
| 1e-6 | 1 × 1e-4 | 503 of 1414 | 0.08ε |
| 1e-9 | 1 × 1e-5 | 209 of 1466 | 0.34ε |
| 1e-9 | 0.01 × 1e-7 | 986 of 1398 | 0.02ε |

An end 0.5ε off the last is told that "it stands 4.642e-8 m from a point of it", which is true and is 90 times its distance. This is the safe side, and it is `Ellipse2::off_carrier`'s, whose doc says so. The PR body does not. An end computed from the ellipse draws in all of them.

**R4. A stored cusp does not lift.** DEMONSTRATED, and not from this PR. The lift writes every joint of no turn as `.tangent()`, a reversed one too. Onto an ellipse arc the replay refuses `JunctionCusp`. Onto a circle's arc, whose lift this PR does not change, it is worse: `Mismatch`, a loop that differs. I found no row for it.

**R5. After `.tangent()`, the near-circle refusal still takes three steps to follow.** DEMONSTRATED (N1 before). "Write `arc_to`"; `.tangent()` takes no `arc_to`; without it `arc_to(Center)` refuses and names `.tangent().tangent_arc_to(p)`, which draws. The unit after this one removes the refusal.

**R6. One slow test that the PR body does not list fails here.** `perf2_name_keying_differential::every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned`, for the eight documents that my report on PR 10553 names, with the same digests. Nothing in this unit touches those documents or how they are written, so I take it to come from below. I did not run it at `3851567ec5`.

**R7. The unit's row says the same as R1's sentence.** BY-INSPECTION. `work/ovoid/ellipse-to-draws-the-stretched-circle-from-a-point-tip.md:90`. It has to follow whatever is decided.

## The six questions

1. **M1: fixed.** `d5s_joints`: 1,500 random joints at each of 11 turns (0 to 10⁴ε over the lesser arm), smooth and reversed, after a line, an arc and an ellipse arc, arms 1e-3 to 10 m, at all three ε. At 0.95ε and under the declared one draws. At 10.5ε and over the bare one does. Neither draws only between, in the band. None draws both ways. Of the loops then closed, all pass validation as far as the unbuilt pair, but for one shape at ε 1e-6, whose first leg is too flat a millimetre ellipse to be told from its chord, and which has nothing to do with the joint. At a smooth joint after a long leg the bare one can say "undecided" and not "zero", since the walk reads the arriving arm first. It names `.tangent()`, and that draws. The reading of a corner bound just past the band is filed.
2. **M2: fixed at all three bands**, 1e-6 included. My first table: the farthest end accepted is now 1.000ε at every slenderness, and the arc lands within 1.000ε of it. `d5s_ends`, 4,000 random ends on each of up to 24 ellipses from 2:1 to 100000:1 and 0.01 to 100 m: accepted up to 1.000ε, and to 1.009ε at 100 m and ε 1e-12, where the coordinates' own rounding is 1.4e-14 m. R3 is the other side of it.
3. **M3 to M5: fixed.** What `StretchEndOffEllipse` says is never under the distance (up to rounding). A factor of 1e-10 is no longer "not positive", and an ellipse draws from each of its points. Each departure's way out draws: my joints show it for `.tangent()`, `.cusp()` and leaving either out, after all three kinds of leg, and the PR's test shows it for a written direction. By inspection: if the leg leaves along the leg before it and the author wrote another direction, leaving that out refuses once more, and names `.tangent()`. N2 and N3 are fixed. R5 stands.
4. **M6: fixed for what it was, with a hole (R2).** `d5_reversed_far_lift`: no mismatch among about 9,000 to 12,000 loops at each ε, where there were up to 499 of 915.
5. **M7: fixed.** Every mutant that lived before is dead, but for one that no longer applies (the read-back's level, which is gone) and the equivalent one. 16 of 16 new ones die.
6. **`chain_shape_random`: the mend is in the test, and is right.** The search drew an ellipse arc on some seeds, and the test's own reader of carriers (`Carrier::of`) panicked on that kind. Nothing under `src` was at fault or changed for it. The reader now holds two ellipse arcs to the same centre, axes and size. It would call one ellipse named along its other axis a different one, but it only ever compares a leg with itself before and after a corner is filleted, which keeps the name. It passed at 60 times the usual depth, and at 8 times on three more seeds.

## Mutants on this head

`review/mutants_second.py`, over `profile`'s `--lib` and `--test all` at ε 1e-9:

| mutant | tests that fail |
|---|---|
| departure read over the leg's own arm / over the arriving arm alone | 1 / 2 |
| a reversed departure taken | 3 |
| the end's lever read at the start | 1 |
| the lever at a leg's start read at its far end, in the walk | 2 |
| validation's lever is the chord | 2 |
| a cusp off an ellipse refused | 1 |
| the read-back never runs | 1 |
| the sweep runs to the end's ray and not its foot | 2 |
| the factor read as a length again / the semi-axis along not gated | 2 / 2 |
| the lift leaves out the ratio / the end / the way round | 1 / 1 / 1 |
| the lift compares the size again | 1 |
| the reversed way out swapped for the other | 1 |

## Rubric, now

Idiom and structure 5: `Curve` took the place of the near-copies, and one reading of a joint serves both doors. Test quality 5: each finding has a row that goes red. Honesty of docs and comments 4: the body tells what moved and what fails, but not that R1's sentence contradicts its own page.

## Style

S1 to S5, S7, S8 and S10 are gone. S6's test follows the recourse now from a bare point, and still not from the tangent tip (R5). S9 stands. One new:

**S11. A comparison's doc proves more than its code does.** `lift.rs`, `ellipse_values`. "With its centre and direction these fix it" is argued for a point of the ellipse, and the code compares another point (R2). Confidence: sure.

## What I executed, and what I did not

On this head: `profile`'s integration suite at ε 1e-6, 1e-9 and 1e-12 (842 passed and 1 ignored at each, my probes aside), its lib tests (100) at 1e-9, the mutants above, and my probes `crates/profile/tests/review_d5_second.rs` (new) and `review_d5.rs` (again). 139 `editor-core` tests, one of which failed (R6): the refusal texts, the wire, persistence, step edits, the path node and the value channel. 97 Python tests, `test_ty` among them, and `review/probe_ellipse.py` again, whose texts are Rust's.

Not run: the viewer's suite, the rest of `editor-core`'s, Python's and the slow set, clippy, the gates and hosted CI.

## Last check

Frozen head `fe28e1c1cf`. Read: what is new since `eb1a1345e5` in the lift, the end's reading and `along`. The texts were not read, so nothing here speaks to R1.

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 1 MINOR, 1 NOTE. The code is right in all three places. The one fix is a sentence of documentation.

Probes are the `d5l_*` tests in `crates/profile/tests/review_d5_second.rs`, run at ε 1e-6, 1e-9 and 1.37e-12 or 2e-12.

### 1. The lift

- **The tables of R2 now differ.** At ε 1e-6 and 1e-9, of the 80 rows with a start 0.5 or 0.9 ε off, 52 read as a mismatch and 28 are not valid loops. None reads as equal. DEMONSTRATED (`d5s_differing_ellipses_that_lift_equal`).
- **No plain loop fails to lift** at ε 1e-6 and 1e-9. Drawn loops with centres to 0, 10 m, 1 km and 10 km off, some within 1e-6 of a full turn, lift stored either way round: 2118 of 2118 at each distance at 1e-6, and 2620 of 2620 at 1e-9. DEMONSTRATED (`d5l_drawn_loops_lift`). At 2e-12 one of 2865 at 1 km is refused by the end's check when stored the other way round, which is coordinate rounding against that ε, and not a false mismatch.
- **The figure is right for one coordinate.** 4096 ulps of a coordinate between 512 m and 1024 m is 4.66e-10 m, and over a factor of 0.01 that is 4.7e-8 m.

**L1, MINOR, DEMONSTRATED. A reader of `ValueEqual` is not told the limit.** `crates/profile/src/lift.rs:89` says that a derived value "differs in its last bits". For an ellipse arc a semi-axis can differ by the vertex allowance over the factor: 5.9e-8 m at 100:1 and 5.9e-7 m at 1000:1, at 1 km. That is said only in `work/profile/an-ellipse-arc-of-factor-under-one-lifts-back-with-its-size-moved.md:27`. `ellipse_values` (`lift.rs:769`) says why sizes are not compared, and gives no bound. Fix: one sentence at `ValueEqual` that says an ellipse arc's semi-axes may be off by a vertex's allowance over the ratio.

**L2, NOTE, DEMONSTRATED. The largest is about 1.3 times the figure.** Each coordinate has the allowance by itself, so a foot can be off by √2 of it, 6.6e-10 m, and a semi-axis by 6.6e-8 m at 100:1. The largest found in 40000 tries is 5.9e-8 m (`d5l_size_read_as_equal`). "About 4.7e-8" holds as an order.

### 2. The end

- **The reading from below is never over the distance.** Both of its halves are sound by argument: the first is the supporting line of a convex function, and the second is the Lipschitz bound of the unstretching. BY-INSPECTION. Over 60000 points, from 2:1 to 1e6:1, centred at the origin and to 1 km off, none is over it past rounding, at `f64` or at `Interval`. The reading from above is never under it. DEMONSTRATED (`d5l_readings`).
- **At 1000:1**, no end within 10 ε is refused as off, and none past ε is taken (farthest 0.9997 ε). Ends within ε do go undecided: 94 beside 2721 drawn at ε 1e-6, and none at 1e-9. At 1e5:1 it is 448 beside 341, and 417 beside 2388. The PR body says so. DEMONSTRATED (`d5l_sweep_between_feet`).
- **The sweep between the two feet is right.** The arc from the start's foot lands within 0.9997 ε of the end. With the end 1 to 300 ε from the start, astride the tip or to one side of it, none of about 33000 drawn arcs goes the wrong way round. DEMONSTRATED (`d5l_near_ends`).

### 3. `along`

DEMONSTRATED (`d5l_along`). Every length from 10.1 ε to 1e150 draws. Of the nine such lengths tried at 1e-9, eight give the unit's own arc bit for bit, and a length of 3 differs in the last bit. Zero, and a length under ε, is `ZeroDirection`. From ε to 10 ε it is undecided. 1e160, infinity and NaN are `NonFiniteDirection`. This is what `.toward` does, through the same function.

### What ran

- The PR's own `profile` suite: 847 pass, 1 ignored, at ε 1e-6 and at 1e-9. At 1.37e-12, without `chain_shape`: 837 pass, 1 ignored.
- At ε 1.4e-12, 14 tests fail. The same 14 fail on main at `95e6746ec`, so they are not from this PR.
- Four mutants of the new code each turn a test red (`review/mutants_last.py`): the foot left out of the lift's comparison, an end accepted from below, an end refused from above, and `along` normalized with no check.

**Not run:** the other crates' suites, the slow tests, the symbolic scalar on the new readings, and hosted CI. The branch has since moved to `6f80f15e5c`, which touches `docs/DESIGN.md` and a tracker row only. I did not review that commit.
