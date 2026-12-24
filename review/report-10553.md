# Review of PR 10553: `ellipse(c, along, a, b)`

Frozen head `db4468a79f64ba7cea51563b0c95411f6ff30d91`. The diff read is `8283430e7..db4468a79`: all of the source, the docs and the new tests.

**Verdict: APPROVE-WITH-FIXES.** 0 MAJOR, 4 MINOR, 7 NOTE.

The ellipse drawn is the one its values say, on every scalar and at every ε that I tried, and it validates wherever a circle of its size does. A saved document comes back the same. What broke is the loft's advice, and what the lift says of an ellipse that it does not take.

The probes are on this branch: `crates/profile/tests/review_d5_whole.rs`, `crates/editor-core/tests/review_d5_whole_ellipse.rs`, `d5w_an_ellipse_template_at_every_size` in `crates/viewer/src/drafts.rs`, `review/probe_whole_ellipse.py`, `review/probe_whole_ellipse_dims.py` and `review/mutants_10553.py`.

## Findings

### MINOR

**M1. The loft's advice leads to a refusal that says to undo it.** DEMONSTRATED. `crates/sweep/src/skin.rs:667`; probe `d5w_the_lofts_advice_followed`.
- A loft of an ellipse against a circle refuses: "draw Profile … as 2 ellipse arcs, starting where it should join the start of …".
- Drawn as 2 ellipse arcs, the profile refuses: "the kernel does not yet read where an ellipse arc meets another segment … Recourse: use an ellipse only as a whole loop, alone in its profile".
- Against a rectangle, with 4 arcs, it is the same.

An author who follows both goes round in a circle. No loft of an ellipse builds at all today: two whole ellipses refuse with "whose wall the kernel does not build yet". That is the true answer in every one of these cases, and the vertex count is read first and hides it. The row `a-sketch-cannot-draw-a-whole-ellipse-…` asks for the words "draw it as arcs", so the text is per spec, and it does not work yet. The PR's test (`an_ellipse_is_asked_to_be_drawn_as_arcs`) checks the sentence and does not follow it, although its file's header says that the change is "followed for each form a loop is written in".

**M2. `WholeEllipseOffForm` is said of an ellipse that `ellipse` draws.** DEMONSTRATED. `crates/profile/src/lift.rs:419`; probes `d5w_moved_and_lifted`, `d5w_off_form_reasons`, `d5w_by_size`.
The refusal means only that no frame replayed to equal numbers. It says "its vertex is at no end of an axis, or it runs clockwise". Both halves are false in these cases, and each table validates:
- **Stored from another axis end, large and slender.** I turned and moved drawn ellipses as tables, and started them at each of the four axis ends. At 1000:1, 76 of 400 are refused near the origin, the smallest with a long semi-axis of 33 m. At 100:1, 14 of 400, from 190 m. At 1.5:1, none. The vertex is at the axis end to rounding. It misses `VALUE_EQUAL_ABS` (1e-12) because the rounding goes with the long semi-axis.
- **A vertex half of ε off the axis end**, along the tangent, at 2 × 1 m. Validation accepts it as on the ellipse.
- **At ε 1e-12 with a semi-axis of 10 km**, some loops that `ellipse` itself drew (8 of 93 at 2:1, 37 of 268 at 30:1).

For any other loop, a difference in numbers is `Mismatch` and a refusal of the replay is `ReplayRefused`, each with its own detail. Here both are swallowed by `is_ok_and`, and a wrong reason is given.

**M3. The lift is not bit for bit, and the PR says that it is.** DEMONSTRATED. `lift.rs:407-433`, `path/ellipse.rs:154`; probe `d5w_by_size`.
The body says "the centre, `a`, `b` and the redrawn loop are the same bits". The redrawn loop is not: 285 of 1000 random directions lift as `ValueEqual`. The lifted `along` is the stored unit vector, and the replay normalizes it again, which can move its last bit, and so the principal direction and the vertex. The centre, `a` and `b` are the same bits, and the direction is within 1.6e-16.
`its_loop_lifts_back_bit_for_bit` (`crates/profile/tests/whole_ellipse.rs:277`) passes because it tries 40 directions that are all written as unit vectors.

**M4. `GUIDE.md` now says that `circle_split`'s count may be a variable.** DEMONSTRATED. `docs/GUIDE.md:1817-1818`.
The sentence was "wherever they take a length or an angle" and is now "wherever they take a value". `circle_split`'s `n` is a value and takes neither: a `Formula` there is `TypeError: 'pncad.Formula' object cannot be interpreted as an integer`. `pncad.pyi` says so too ("`n` is structural, a plain integer").

### NOTE

**N1. "Not yet" in `pncad.pyi` leaves the loft out.** BY-INSPECTION. `crates/pncad-py/pncad.pyi:1934`: "an `extrude` or `revolve` of one does". A loft refuses as well (M1), and the PR body lists it.

**N2. Two places in the viewer's README still name two whole-loop templates.** BY-INSPECTION. `crates/viewer/README.md:218` ("a circle or a rectangle on a row of a loop that has other steps") and `:1144` ("a circle and a rectangle are whole"). The ellipse is a third of both.

**N3. An infinite or enormous semi-axis is told to move nearer the origin, or that it may be a kernel defect.** DEMONSTRATED. `ellipse(…, a = inf, b = 1)` passes the semi-axis gate and refuses in the read-back: "whether an arc the path built starts on its own carrier is undecided … report it as a possible kernel defect". Only a caller of the Rust or Python door can write one.

**N4. At ε 1e-12, some ellipses refuse where a circle of the same size draws.** DEMONSTRATED. With the long semi-axis at 10 km, 907 of 1000 refuse at 2:1, and a circle there draws for 224 of those. They refuse by name as scene resolution or in the band. At 1 km and below none refuses.

**N5. The direction's length is read against a length tolerance.** DEMONSTRATED. A dimensionless `along` of 5e-10 is "zero", and one of 3e-9 is undecided "or, if this size is intended, tighten the tolerance below 3e-10 m". At ε 1e-6 the range that the brief names, down to 1e-6, starts on that edge: 1e-6 refuses there and 2e-5 draws. This is `.toward`'s rule, but `.toward`'s components are lengths (PATHS-DESIGN §2a, item 5), and `ellipse`'s are a scalar pair in the document and in Python. The first text tells the author to scale up. The second, in the band, does not.

**N6. `three_sections_of_different_counts_come_to_one` fails at the frozen head**, as the PR says. It fails on this unit's base (`8283430e7`) too.

**N7. A pin of saved text fails at the frozen head, and the PR does not say so.** DEMONSTRATED, and not from this change. `perf2_name_keying_differential::every_corpus_documents_names_read_back_and_its_persisted_text_is_pinned` (slow set) says that eight documents moved: `axis_projection`, `die_composed`, `die_composed_tour`, `die_pips`, `die_tool`, `kitchen_sink`, `pin_in_bore`, `revolves_on_one_axis`. It fails on the base with the same 35 digests, so "nothing already saved moves" holds for this unit. I found no tracker row for these eight. `work/green/main-red-eighteen-corpus-documents-placed-bits-and-persisted-text-moved-after-8d4547cd.md` is an earlier move of the same pin.

## The claims

1. **The loop drawn is what the four values say: HELD.** 4,000 random ellipses at each centre distance (0, 10 m, 1 km, 100 km), sizes 1 mm to 1 km, `b` from `a`/1000 to 1000`a`, `along` of length 1e-4 to 1e6, at ε 1e-6, 1e-9 and 1e-12. The worst point is 8e-14 of the scene off my oracle, and the direction 2e-16. 300 each on `f64`, `Interval` and `Sym<Interval>`: my values are inside every enclosure, the widest 1.4e-13 m. Nearly zero: N5.
2. **It validates wherever a circle of a like size does, and refuses beside another loop: HELD.** No ellipse drew and then failed to validate, at any ε. At ε 1e-6 and 1e-9 none refused where the circles of both its semi-axes validate. Beside or inside another loop it is `EllipsePairUnbuilt` (the PR's rows, and mine from Python). The exception is at ε 1e-12: N4.
3. **Names are stable: HELD as far as it can be tested.** The one piece is `Piece(0)` of the step, whichever semi-axis is longer. Its id is the step's, which no edit of a value touches (BY-INSPECTION). No body can be made of an ellipse yet, so no name on a face or an edge could be read back.
4. **The round trips: HELD, but for the lift (M2, M3).** Save, load and save give the same text and the same value. All six numbers were each driven by a variable: a warm memo gives what a cold run does, `a` and `b` swapped included. Over a range of ±0.25 on each, the profile builds at `Sym<Interval>`. A range of `a` that crosses `b` refuses at the step, and says to narrow the box. The wire fixture gains lines and loses none, and the 35 corpus documents save to the same text as on the base (N7). Python's texts are Rust's.
5. **`WholeEllipseOffForm`: BROKEN (M2).** A principal direction stored across, against, or along the vertex's axis lifts. A clockwise one refuses, truly. A circle, a flat one, half a turn and two turns refuse earlier, by their own names. No bad table reached this refusal.
6. **The three silent sites were all of them: HELD.** I listed every file that names a form of `Circle`, `CircleSplit` or `Rectangle` and none of `Ellipse`, and read each use in `src`; read every user of `carrier_radius`, `carrier_pieces`, `CIRCLE_PIECES` and `LoopForm`; and searched for tests on one vertex or one segment. `carrier_radius` is `None` for an ellipse, and both its readers are right to pass it over. I found prose only: N1 and N2.
7. **The button and `tall_list` change nothing else: HELD, mostly BY-INSPECTION.** The re-indented verb menu is the same code. `tall_list` sets a global default while the list is laid out and puts it back; a tooltip opened inside the list is the only other popup that could read it, and it takes its size from its words. The template draws and validates at 27 outlines, 0.1 µm to 1 km, in mm, m and inches. The rows `the_verb_menu_is_whole_or_scrolls` and `path_authoring` pass.
8. **The loft's advice works when followed: BROKEN (M1).**
9. **The rows can go red: HELD, with three survivors that matter little.**

`review/mutants_10553.py`, over `profile`'s `--lib` and `--test all` at ε 1e-9:

| mutant | tests that fail |
|---|---|
| semi-axes swapped / vertex at the longer one | 26 / 24 |
| vertex at the other end / clockwise | 2 / 26 |
| direction misread | 4 |
| the gate on `b` dropped / the names of the semi-axes swapped | 1 / 1 |
| near-circle gate skipped | 2 |
| the lift tries two frames of four / keeps the semi-axes on a quarter turn | 1 / 1 |
| the step draws no piece | 27 |
| **the read-back skipped** | **0** |
| **the ellipse's centre is no place for a loop that drew nothing** (`path/prefix.rs:33`) | **0** in `profile`; `editor-core` reads it, and I did not run that suite under the mutant |
| the walk takes it for an arc / for a line (`path/shape.rs:1105`) | 0 / 0 (nothing reads the kind of a loop's only piece, so likely equivalent) |

The read-back is a guard on this crate's own arithmetic, and N3 and N4 are where it answers. The same survivor stands in PR 10480's report.

10. **The author's seven differences.** Six are sound. The one on the lift is not true as written (M3). Not listed: the lift's refusal for reasons other than its words (M2).

## Spec deviations

The row asks that the four values "lift back bit for bit". The PR says that `along` does not, and is right to. It does not say that the loop does not (M3). The row's last item, on the loft, is met in words (M1).

## Rubric

1 is poor and 5 is excellent.

- **Idiom and structure: 5.** One lowering through the same `stored` and read-back as `ellipse_to`, and one arm in each place that needed it. The walk's flag became the piece's own kind.
- **Test quality: 4.** The geometry, the gates and the lift go red at once under mutants. The two that promise more than they check are under Style.
- **Honesty of docs and comments: 4.** What does not work yet is said where it is offered, and what failed is named. M3 and M4 are the exceptions.

## Style

Questions exercised: Q1 to Q8. S1 and S2 matter most.

**S1. A test's name is wider than what it tries.** `crates/profile/tests/whole_ellipse.rs:277`. `its_loop_lifts_back_bit_for_bit` holds only for directions written as unit vectors, and its doc comment says "**The loop `ellipse` draws lifts back bit for bit**". The case that breaks is the ordinary one, `(3, 4)`-like input, and that is left out. The loop just above it in the same file does try `(3, 4)`, without lifting. Confidence: sure.

**S2. The test of the advice stops at the sentence.** `crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs:280`. The file exists to follow the advice for each form, and its other forms are followed until they build. The ellipse is the only one that is not, and nothing there says why. It is likely that other recourses that name a step not yet usable have the same gap, so a sweep of the texts that name `ellipse_to` or "ellipse arc" would be the place to look. Confidence: sure.

**S3. `NonpositiveEllipseSemiAxis` carries `axis: &'static str`.** `crates/profile/src/path.rs:1785`. The two values are "along" and "across", and are also words in the sentence, so a caller matches on prose. `NonpositiveRectangleSide` does the same, so it follows the pattern beside it. Confidence: unsure.

**S4. Eight lists of the whole-loop forms, each written by hand.** `crates/viewer/src/sketch.rs:346, 364, 378, 3192, 3232, 3386, 3461, 3524`, and six more in `crates/editor-core/src/program.rs`. Each gained `Ellipse` beside `Circle`, `CircleSplit` and `Rectangle`. The compiler catches a missing one, so nothing is wrong. That four variants mean one thing is said nowhere but in those lists. Confidence: likely.

**S5. The template for an ellipse copies the circle's fit.** `crates/viewer/src/drafts.rs:3030-3046`. "What was wanted if there is 1.5 times the room, else what fits in the room over 1.5" is now written for the circle and again for the ellipse, with the constant. Confidence: likely.

**S6. `ShapeKind::Path` is answered three times in one function.** `drafts.rs:2973, 2999, 3047`. The early return at the top means that neither later arm can be reached. They are there because the `_` arm was made exhaustive, which was the right repair, and each returns a value that looks like a real case. Confidence: sure.

**S7. `tall_list` reaches the list through a global.** `crates/viewer/src/widgets.rs:3379`. It writes the context's style twice in every frame for every row of the editor, open or not, and puts back what it read. An early exit between the two would leave every popup in the program tall. The doc says why `egui` leaves no nearer door. Confidence: unsure.

**S8. `StretchNearCircle` is now also said of an ellipse that nobody stretched.** `path.rs:1973`, `gate.rs`'s `PathStretchRound`. The sentence was made to fit both, and the name was not, and Python authors match on `stretch_near_circle`. Confidence: likely.

**S9. `StepArg::DirX`'s doc is now three roles in one sentence.** `crates/editor-core/src/node.rs:259`: "or an `ellipse_to`'s stretch direction's, of a unit vector, or an `ellipse`'s direction's". One is a length ratio, one must be a unit vector and one may be any length, under one role name. The brief says that `ellipse_to` will follow, which leaves two. Confidence: unsure.

## What I executed, and what I did not

Run on the frozen head:
- `profile`'s integration suite at ε 1e-6, 1e-9 and 1e-12: 834 passed and 1 ignored at each. Its lib tests (94) at ε 1e-9.
- `editor-core`: 139 passed and 1 failed (N7) of the wire, persistence, vocabulary, refusal text, step edit and path node rows, and the loft advice rows, of which one failed (N6).
- `viewer` lib with `app`: 214 passed (`sketch`, `drafts`, `widgets`, `forms`, `pane::profile`). Of its integration suite, 25 passed: the verb menu row and `path_authoring`.
- Python: 211 passed, `test_ty` among them, and my two probes.
- `scripts/work.py lint`, and 15 mutants.

Not run: the rest of the `editor-core`, `viewer`, `sweep` and Python suites, the rest of the slow set, doctests, clippy, the gates and the wasm build. I did not open the viewer's window, or type into the row's fields.
