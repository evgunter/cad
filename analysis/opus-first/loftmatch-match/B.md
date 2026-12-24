# Review of PR 10667

## 1. Verdict

**APPROVE-WITH-FIXES**, at `dfdefbe8bfcba7bb4ae508af76f860171e98dc81`.

The kernel resolver, the cut, the document's piece-and-fraction ends and the names all held under every probe I wrote. The fixes are one stale test that the gate will turn red on (MAJOR 1), a half of claim 5 that the code does not do (MINOR 2), and test and stub gaps. Probes are pushed as commit `<probe commit>` on `<probe branch>` (no trailer, no session link). No other review's branch, messages or artifacts were read or glimpsed.

## 2. Findings

### MAJOR

**1. A viewer test still asserts the refusal this PR removes, and the gate's `app` row will be red on it.** `crates/viewer/tests/drive.rs:86`, `a_rectangle_lofted_to_a_circle_refuses_by_the_profiles_names` (feature `app`), asserts the headline "a loft joins its sections vertex by vertex, in order from where each outline starts, but Profile 1 has 4 vertices and Profile 2 is a circle … Recourse: write Profile 2 as a split circle of 4 arcs …" at lines 146-151. Confidence: sure. BY-INSPECTION; I did not build the `app` feature.
- `rg "vertex by vertex"` finds that sentence only in this test. No source produces it any more.
- The loft tool writes `in_order` (`crates/viewer/src/session.rs:5558`), and `in_order` on a rectangle and a circle now says "the match `in_order` joins the vertices … (a circle, read as two arcs) has 2. Recourse: match them with `struts` …" (run from Python, below).
- The test was green on main: nightly 51517239357's job "viewer app feature (eframe + wgpu)" failed on `range_reading::a_settled_side_says_more_time_will_not_help` alone.
- The PR's gate never ran it: every row of the gate at the head is `skipped` (draft), and the probe runs default features.
- The PR body's sweep searched symbols (`check_shapes`, `SectionShapeMismatch`, `SectionMismatch`) and the deleted file names. It could not match the sentence asserted elsewhere.
- The test's own doc says "the circle is given no vertices to count … Red where … the circle's two arcs are counted". The new sentence counts them. That is a choice someone should make on purpose when the test is rewritten (see MINOR 4).

### MINOR

**2. An edit reports `StrandedStrut` only when the piece's step is gone, not when a kept step stops drawing the piece.** `crates/editor-core/src/edit.rs:8571` (`stranded_struts`) tests `new.profile_of_step(piece.step).is_none()`. Confidence: sure. DEMONSTRATED from Python: a square lofted by four struts to `circle_split(…, 4, 225°)`, then `DocEdit.set_program` to three arcs keeping the step. `last_maintenance` holds four `anonymous_var_removed` and no `stranded_strut`. `evaluate` then refuses: "strut 4 of its match ends on section 2 at a piece 3 that Profile … no longer draws."
- Nothing is silently re-pointed, and the refusal is typed, so the first half of claim 5 holds.
- The PR body's sentence "If the piece goes away, the loft refuses typed and the edit reports `StrandedStrut`" is wider than the code. `loft_structure_fault`'s doc (edit.rs:8321) does say that this case is evaluation's.
- `StrandedAxis` has the same rule, so the class is wider than this unit.

**3. The Python stub does not say what the binding does for `stranded_strut`.** `crates/pncad-py/pncad.pyi:7671-7674`: `Maintenance.variant`'s list of words omits `stranded_strut`, and the class doc has no paragraph for it. Confidence: sure. DEMONSTRATED: after redrawing a section's rectangle, `doc.last_maintenance` printed four rows, each `variant == "stranded_strut"`, the same `node`, `name is None`, and `str()` of `Maintenance("stranded_strut")`. No accessor says which strut, section or piece, so the rows cannot be told apart from Python.

**4. The unit's tests do not pin where a `Vertex` end lands on a loop drawn clockwise.** `crates/editor-core/src/eval/anchor.rs:339` (`ProfilePieces::vertex_at`). Confidence: sure. DEMONSTRATED by planted fault: with `vertex_at` returning the canonical side's place (`place_of(&amp;self.edges, …)`), all seven tests of `a_documents_loft_holds_its_match` stayed green, and only my probe `review_loft_match_doc_probes::sections_drawn_in_opposite_senses_join_where_they_say` went red. The code at the head is right: that probe is green there, on a clockwise square lofted to a counterclockwise one in both section orders, volume 12 to 1e-9. `a_fraction_is_counted_the_way_the_side_was_drawn` lofts two clockwise squares with the same ends on both, so a consistent error cancels.

**5. Rows of worth went with the two deleted test files.** Confidence: likely. BY-INSPECTION of `git show a21e4c18c:crates/editor-core/tests/a_loft_refusal_asks_for_what_the_loop_can_take.rs`, except where marked.
- `a_circle_split_at_the_corners_lofts_to_the_square`: this way through still exists and still builds (run from Python: `in_order`, square to `circle_split(4, 225°)`, volume 109.635). No document test holds it now.
- `the_names_said_of_unlabelled_and_twin_profiles` and `the_sentence_over_holes_and_three_sections`: the new document refusal test uses two labelled one-loop profiles only.
- `a_repeated_circle_hole_reads_as_a_circle`: the new wording decides "a circle" from the shape of the piece list (`crates/editor-core/src/eval/mod.rs:2580-2590`), where the deleted `written_forms` read the program. DEMONSTRATED: a `circle_split` in two is now also said as "(a circle, read as two arcs)", and the comment above it, "The document's word for it is one curve", is not true of that loop.

**6. The refusals count from two bases in one sentence, and one has a stray article.** `crates/sweep/src/strut.rs` (`write_naming`, `MatchSite`'s `Display`), `crates/editor-core/src/eval/mod.rs:3640-3649`. Confidence: sure. DEMONSTRATED by reading the output of my runs.
- Struts and sections are said from 1, and loops, vertices, sides and pieces from 0: "vertex 2 of section 1's loop 0"; "strut 5 ends at a vertex of loop 0 step 1"; the recourses say "count them from 0".
- The same strut is `strut: 3` in `Maintenance::StrandedStrut`, index 3 in the Python list and in `SlotId::StrutFraction`, and "strut 4" in the refusal.
- "ends on section 2 at a piece 1 that Profile … no longer draws" reads "a piece 1".
- The row this unit closes was opened on "the sections are numbered twice, differently".

### NOTE

**7. Square to round to square refuses at v-degree 2.** Confidence: sure. DEMONSTRATED in Rust (my hole probe, reported and not asserted) and in Python: "the lofted body is not a finished body: faces meet badly at an edge (6): along an edge, the faces meet at a corner at sample 3 and smoothly at sample 4 … too near to classify", the sentence six times over.
- Round, square, round at v-degree 2 builds. Square, round, square at v-degree 1 builds.
- At v-degree 1 the same shape also refuses if the circle touches the square's sides (radius equal to the half side).
- The open row `work/loftmatch/the-loft-door-builds-bodies-with-a-mixed-dihedral-along-a-ruled-seam.md` is this. I state no cause beyond the message. With struts it is now on the main road, and that row could take this evidence.

**8. The gate has not run at the head.** Confidence: sure. Looked up by `gh api`.
- Every check at `dfdefbe8b` is `skipped` except `gate ok`, `change filter` and `merge ref` (draft PR).
- Probe 51607331511 is `success` at `2993c4959` as the body says, and `git diff --stat 2993c4959 dfdefbe8b` is two tracker files. Probe 51593753552 is `failure` at `db2d19d46`, as the body says.
- The probe is the fast tests. Lint, the slow set, the Python suite, the `app` row and the demos have no hosted run at this head.

**9. The reds left alone: the head matches the body; the merge base was not run.** Confidence: likely.
- I ran the four suites at the head. `edit_placement_corpus_bits`, `lib_g16_corpus_name_digests` and `perf2_name_keying_differential` each differ in the same eight documents: `axis_projection`, `die_composed`, `die_composed_tour`, `die_pips`, `die_tool`, `kitchen_sink`, `pin_in_bore`, `revolves_on_one_axis`. `loft_prism` holds its re-taken pins. `name_words_corpus` fails on `SAID_DIGEST` (0x645948d5125cf85a computed).
- Only `loft_prism` among the corpus documents holds a loft.
- Main's last nightly (51517239357, at `b5f71c32d`, 2,567 commits before the merge base) does not list any of the four as failed in its failed jobs' logs. The revolve corpus changed on main after it (PRs 10292 and 10323 are in that range).
- Not checked: that they are red at the merge base itself, and that this PR's share of `SAID_DIGEST` is the loft's tag alone.

**10. The file door's messages.** Confidence: sure. DEMONSTRATED from Python on a doctored save.
- No `matching`: "missing field `matching` at line 409 …", with the regenerate recourse. Good.
- `"wrap"`: "unknown variant `wrap`, expected `in_order` or `struts`". Good.
- An unknown end kind and a fraction as text are as clear.
- A strut with no ends: "strut 1 of Loft … has 0 ends for 3 sections."
- `"matching": {}`: "persist: body line 408 column 24: expected value". It names no field and has no recourse.

**11. The Python door, as a user meets it.** Confidence: sure. DEMONSTRATED.
- A call in the old shape, `Node.loft(first, then, Formula.count(1))`, raises "missing 1 required positional argument: 'v_degree'", which names the wrong argument.
- `LoftMatch.struts` given a list of lists raises "'list' object is not an instance of 'tuple'". Every new strut must be written `(ends, None)`, as the guide's own example does with a comprehension.
- A loft's match cannot be read back from a `Doc` (only `strut_ids`), so after `load` it cannot be edited without rebuilding it from memory.
- `strut_fraction` is not addressable by its word, so a strut is moved by rewriting the whole match.
- `repr` is `LoftMatch(6 strut(s))`.

**12. One redrawn step reports one `StrandedStrut` per strut.** `edit.rs:8571`. Confidence: sure. Five rows in the unit's own test, four in my Python run, for one cause.

**13. The row's driven scenario still ends in a refusal.** Confidence: sure. BY-INSPECTION. The loft tool writes `in_order` without showing it, and the new recourse ("match them with `struts`") names a lever the viewer does not have. The PR body says so and `the-loft-tool-has-no-row-for-the-match` holds it.

## 3. Spec deviations

| Departure from PR 9154, the README paragraph or the row | Reported? |
|---|---|
| `in_order` counts a `circle`'s two joints and builds (two circles gave 205.2505 ± 0.0107 against the frustum's 205.2507). The row's design note says `in_order` on a whole circle refuses. | Reported in the row's 12-24 note and the README's *Not yet*; scheduled on `circle-lowers-to-one-segment`. Not under the PR body's "Deviations". |
| The loft tool fills `in_order` always and does not show it (decision 3: fills where it builds, shown before Commit). | Reported, with a row. |
| `StrandedStrut` is reported for a dropped step only (MINOR 2). | Silent: the PR body states the wider rule. |
| An ellipse arc refuses before the match is asked. | Reported. |
| `wrap`, and two struts through one point. | Reported, with rows. |
| A saved document with a loft does not load. | Reported. It follows from "no default". |
| The refusal counts a circle's two arcs, where the closed row of PR 9820 and the `app` test held that it counts nothing the author did not write. | Silent (MAJOR 1, MINOR 5). |

A correction to the dispatch: claim 6's "what starts at a vertex keeps the name that it had on main" holds for a strut at a vertex of every section the entity spans. A wall that starts at a vertex of one section and within a side of another carries `PastStrut`, which is what `emit_sweep.rs`'s `Sections` doc says and is right.

## 4. The claims

1. **Built as ratified, nothing implicit: held**, with the viewer's silent `in_order` as the one door that fills it in (reported, other row). Non-test callers of `LoftMatch::InOrder` (`rg`): the path sweep's own, test supports, demos, and `viewer/src/session.rs`. Every vertex without a strut refused typed in my runs.
2. **The resolver: held.** Probes at the head, all green:
   - A triangle to a hexagon over every start of each loop (3 × 6) and two list orders: closed mesh, volume equal to the exact blended-polygon volume. From Python the same body measured 467.1057158514987 against 467.1057158514987.
   - A hole from square to round, written clockwise, equals the block less the same loft as an outer loop: two sections at v-degree 1, three at v-degree 1, and round-square-round at v-degree 2, all with `check_mesh` clean.
   - Three struts in the opposite order round one section refuse `StrutsCross`.
   - Not checked: refusals inside the band beyond the unit's own rows.
3. **Fractions by arc length, exact cut: held.** On a 270° arc cut at 1e-7, 1e-5, 1e-3, 0.25, 1/3 − 1e-9, 1/3, 1/3 + 1e-6, 0.5, 0.5 + 1e-12, 2/3, 0.999 and 1 − 1e-5: the seam starts at the angle the fraction says to 1e-12 on both sections, both rims stay on their circles to 1e-12, every body meshes closed with the uncut volume, and none refused. "As drawn" held on a clockwise loop (the unit's test, and my mixed-sense probe).
4. **The bodies: held for those I built** (above, plus the guide's spout at 1377.185 ± 0.032 and a three-section document loft at twice `square_to_round_volume(4, 10)`). **`in_order` equal to main's: not checked by a run of mine.** By inspection `InOrder` resolves to the identity round and `cut_sections` returns the sides uncut. I ran no differential against the merge base.
5. **Edits: first half held, second half broken (MINOR 2).** Run:
   - a fifth corner inserted with every step kept: no strand reported, and the loft refuses `VertexWithoutStrut` for the new corner;
   - a leg dropped: `StrandedStrut` for strut 3 alone, and `LoftStrut` at evaluation;
   - a circle redrawn with no step kept, from Python: refuses, and the match written again builds (the unit's test);
   - a fraction written through `SetParam` on `StrutFraction`: moves the strut, renames nothing; 1.25 refuses `EndNotWithin`.
   - Not checked: reordering steps, a repeated block (`each`), undo, inline, copy of a part. Split is the unit's own test only.
6. **Names: held.** A rectangle, circle, rectangle loft at v-degree 1 evaluates, so its table took every name once. The names are equal after save and load, and the save of the load is byte-equal. Ids: `fill` and `keep_or_fill` read, not attacked.
7. **File and Python doors: held, less MINOR 3 and NOTEs 10 and 11.** Written loads back equal, in Rust and Python.
8. **Refusals and recourses: held where followed.** `in_order` on unequal counts, then struts, builds. `VertexWithoutStrut`, then the strut added, builds. `NotDrawn`, then the match rewritten, builds. `EndNotWithin`, `EndsShared`, `StrutsCross`, `StrutEnds` and `StrutPiece` were read and not followed to a build. **"Nothing of worth was lost": broken in part (MINOR 5).**
9. **Pins and reds: held at the head; main's side not run (NOTE 9).**

## 5. What using it showed

- **The guide's example runs as written** and is the right first example. Its `end()` helper is what every user will write first: `Piece(doc.step_ids(profile)[0][0], Role.piece(k))` is a long way to say "side k".
- **The first try goes well.** `in_order` on a rectangle and a circle says what is wrong and names `struts`. Four corner struts are then told "the start of piece 0 of loop 0 step 0 in Profile … has no strut", and adding the two builds. The cost is knowing that a circle has two vertices and which arc is piece 0. Six struts for the most common loft is a lot, as the design said it would be until `wrap`.
- **A polygon's pieces are legs of steps 1 on**, with step 0 the start. I had to learn that from a test.
- **Scope.** Square to round, triangle to hexagon, a hole that changes shape and three sections at v-degree 1 all build. The duct that goes square, round, square smoothly (v-degree 2) does not (NOTE 7), and that is the next thing a person tries.
- **Editing a match from Python is all or nothing** (NOTE 11).
- **Errors are typed and mostly say what to do.** The counting bases are the main friction (MINOR 6).

## 6. Rubric

- **Idiom and structure: 4.** One resolver, one cut (`cut_at` now serves `segment_pieces` too), the match stored as a rule. Marked down for the id plumbing written a second time and for surface that has no reader yet (Style 1, 3).
- **Test quality: 3.** The kernel tests pin the contract (exact rims, list order, refusal by kind, a volume with its own quadrature). The document tests miss the reversed-loop vertex (a mutant survives), a kept step that loses its piece, more than two sections with struts, and unlike shapes round a hole.
- **Honesty of docs and comments: 4.** The README's *Not yet* and the code's own docs are straight, `loft_structure_fault`'s included. The PR body overstates the strand report and its sweep, and one comment is untrue of a split circle.

## Style

Questions exercised: Q1 (both greps and a read for data written twice), Q2 (the grep over the touched files, no hit of note), Q3 (assertions read one by one in the two new test files), Q4 (text searches for the old sentence and advice: found MAJOR 1), Q5 (`strut.rs`'s module doc against its contents), Q6 (each deferral looked up under `work/`), Q7, Q8.

**The three that matter most are 1, 3 and 6.**

1. **Strut ids are section ids written again.** `node.rs` (`StrutIdFault` beside `SectionIdFault`), `persist/check.rs` (`StrutIdBreak` beside `SectionIdBreak`, and the second loop in `validate_snapshot`), `edit.rs` (`check_strut_ids`, `strut_ids_recourse`, `stranded_struts` beside `stranded_axes`), `refactor.rs` (`StrutMap`, `NameOnDroppedStrut` twice). Each says "as X does" in its doc, which is the copy naming itself. A third minted list on a node would be a third copy. Confidence: likely.
2. **Two checks of one rule, with two sentences.** `LoftFault::StrutEnds` (`edit.rs`) and `MatchError::EndCount` (`strut.rs`); `StrutFault::LoopsApart` and `MatchError::NoSuchLoop`. `kernel_match` (`wire.rs:6629`) zips ends with sections and so drops extra ends silently, which is safe only because the door ran first. Confidence: unsure.
3. **Surface with no reader in this unit.** `Rim`, `Round::rim`, `Round::points`, places that repeat, and the unit test `a_walk_tells_a_shared_point_from_a_whole_loop` (`strut.rs:76, 151, 953`): `rg` finds no reader outside the file, no reader of `Rim::Side`'s fields at all, and `cut_loop` meets `Rim::Point` with `unreachable!`. It is the next unit's structure landed early and exported. Confidence: likely.
4. **`counted()` stays in `skin.rs:469`, and `strut.rs` writes the singular and plural inline four times.** Confidence: sure.
5. **"A circle" is decided from the shape of a piece list** (`eval/mod.rs:2580`), not from the program that the deleted `written_forms` read. Its comment is false for `circle_split` in two. Confidence: likely.
6. **Counting bases and the strut's three addresses** (MINOR 6): list place in `SlotId::StrutFraction` and `Maintenance`, ordinal in sentences, minted id in names. `emit_sweep.rs` says a name never reads the list place, and the slot does. Reordering the list re-keys every fraction slot. Confidence: sure on the bases, unsure whether the slot should be keyed by id.
7. **A tuple that grew by one.** `NameMaps` is five positional maps read as `self.maps.3` and `self.maps.4` (`refactor.rs:2759, 2763`), and `wire_loft` now allows `too_many_arguments`. Probably one of several: `carry`'s return is the same five. Confidence: likely.
8. **`Sections` in `emit_sweep.rs`** has three bodies of one shape (`strut`, `section_vertex`, `cap_vertex`: "at vertices, then the old name, else pieces and the strut") and passes the segment constructor as a `fn`. Confidence: unsure.
9. **An assertion on constants.** `a_lofts_match_decides_its_walls.rs:128`, `assert!(785.0 &lt; want &amp;&amp; want &lt; 2000.0)`, checks a reference computed from literals against literals. It cannot go red with the kernel. Confidence: sure.
10. **The reference volume is a second copy of the fixture.** `square_to_round_volume` (`sweep/src/test_support.rs`) hardcodes the 20 × 10 rectangle and the six struts that `square_to_round()` and the document test write again. It would agree with a changed fixture only by hand. Confidence: likely.
11. **`write_naming` is two hundred lines of one match** whose sentence parts recur. Taste. Confidence: unsure.
12. **The Python `LoftMatch.struts` takes `(ends, id | None)` pairs**, so the guide's first example needs a comprehension to add `None` to every strut. Confidence: unsure.

## 8. What I did not run

- The `app` feature of the viewer (MAJOR 1 is by inspection).
- The Python suite, `ty`, the lint gates, clippy, and the demos.
- The unit's own suites as suites. I ran `a_documents_loft_holds_its_match` once, under the planted fault only.
- Anything at the merge base: no `in_order` differential, and no run of the four pin suites there.
- Interval, dual or symbolic scalars; any ε other than the default.
- Refusals inside the band beyond reading the unit's rows.
- A repeated block (`each`), step reordering, undo, inline, a copy of a part, `SetLoftSections` that reorders sections.
- A planted fault in the kernel resolver. I judged `the_order_of_the_list_moves_nothing` and my start-rotation probe to cover the start offset by reading, not by mutant.

The probe tests in `<probe commit>` (`crates/sweep/tests/review_loft_match_probes.rs`, `crates/editor-core/tests/review_loft_match_doc_probes.rs`) each cost well over 0.25 s and are not entered in `.config/nextest.toml`'s slow set. Whoever keeps them adds the rows.
