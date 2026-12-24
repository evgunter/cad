# Review of PR 10480: `ellipse_to`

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
