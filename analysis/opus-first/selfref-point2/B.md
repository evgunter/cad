# Review of PR 11480 (SELFREF U1) at eba1e819d4, base 275945ea50

Independence: I read nothing of the other review. Process listings showed me that its directory exists, and I opened nothing in it. I posted nothing on the PR. My probes are on `selfref/<lane>` (a54c0de55f). Two test functions in `crates/editor-core/tests/<probe>.rs` and one in `crates/viewer/tests/profile_edit.rs` (<probe>) are red on purpose; they state findings 1, 2 and 3.

## 1. Verdict

**NOT-MERGEABLE-AS-IS.** The representation is sound, and I would not change its shape. Two things block it:
- Split and inline silently un-share a shared point (finding 1), which falsifies the unit's main promise.
- The path editor refuses a one-coordinate move that the body and the tracker row say it accepts (finding 2).

There is also no hosted test evidence at the head. The PR is a draft, so every hosted test job was skipped, and the body's own suites ran before two base merges. My fast run in finding 7 fills part of that gap. The body's open slow reds are still open.

## 2. Findings

**1. MAJOR. Split and inline turn one shared point into two.** `editor-core/src/refactor.rs`, `remap_with_selects` (the `relined` arm, ~947–981), then `name_selections`. Confidence: sure. DEMONSTRATED by `split_and_inline_keep_a_shared_point_shared`.
- Input: `c = (w, 0.25)` named, one profile with two circles about `c`, extruded and placed. Split the three nodes out, or inline a part holding them.
- Result: loop 0 reads the part's `c`, and loop 1 reads a new unnamed point. Both doors succeed and report nothing about it.
- Moving the part's `c` to (3, 3) then leaves loop 0's centre at (3, 3) and loop 1's at (0.5, 0.25). The bore comes apart.
- Cause: when no earlier node carried the point, each seat of the same node gets its own copy of the written definition. Only the first copy is mapped and takes the name.
- By reading, two nodes that share a point are fine, because the second finds it in `vars.map`.
- The body lists split and inline under "Read and left alone".

**2. MAJOR. Moving one coordinate of a named point in the path editor is refused.** `viewer/src/session.rs:385`, `carry_unmoved`. Confidence: sure. DEMONSTRATED by `profile_edit::moving_one_coordinate_of_a_named_point_lands`.
- Input: the PR's own viewer fixture, with `EditSteps` changing the second circle's centre from (0.001, −0.002) to (0.003, −0.002).
- Result: `Edit(SharedVarNeedsName { var: #3…, name: None })`. Moving both coordinates is accepted.
- Cause: the unmoved coordinate is kept as a read of the unnamed number that `c`'s definition still reads, so that number gets two readers.
- The person is told to name a variable they never saw. By reading, it also happens when only one step reads `c`.
- The body and the filed row `the-path-editor-unshares-a-named-point-it-moves` both say the step "leaves the shared point".
- Reach today is a document written through the API, since nothing in the viewer names a point yet.

**3. MINOR. `SetProgram` accepts a deleted length as a point.** `edit.rs:1447`, `lower_operand2`. Confidence: sure. DEMONSTRATED by `a_deleted_number_is_no_point`.
- Input: a circle whose radius read a now-deleted `r` (a length), and a `SetProgram` whose centre is `Operand::Var(r)`.
- Result: accepted. The document also saves and loads.
- The `kept` arm returns before the kind check, and `kept` holds dead lengths and dead points together. By reading, a dead point at a number's slot has the same shape.

**4. MINOR. A fresh-table `Point2` is refused as "a source".** `edit.rs` ~1060, `Lowering::start`. Confidence: sure. DEMONSTRATED.
- Message: "d is a source in an edit's fresh table … Recourse: define it as a read of a body, by its node, port or variable."
- It is not a source, and the recourse cannot be followed. The narrowing is not in the body.

**5. MINOR. `PointElsewhere` offers a recourse a path cannot take.** `edit.rs` ~4972. Confidence: sure. DEMONSTRATED by `a_path_reads_a_point`.
- A second `Path` reading `c` is told to "draw the two profiles on one frame".
- `share_coordinates` admits only two `Profile`s, so two paths, or a path and a profile, never share a point.
- The body says "steps of one profile, or of profiles drawn on one frame". The new refusal does not say a path is excluded.

**6. MINOR. Six of 18 planted faults survive the tests** (see claim 8). Confidence: sure. DEMONSTRATED against the new module and the `editor-core` fast set. The two that matter most:
- `check_definition` skipping points. With it, `DefineVar c = Point2([c, 0])` is accepted: a point defined by itself, at the edit door.
- `point_bit_eq` always true. Two stored programs that differ only in which point a step reads then compare equal, and that answer feeds the replay identity and the diff.

**7. NOTE. Fast evidence at the head.** 3,409 rows of `editor-core` that `nextest.toml` does not name, default ε, one process: 3,272 passed, 136 were ignored, 1 failed. The failure, `split_pinch_keeps::the_kite_moats…`, passes when run alone, so I read it as order dependence. The binary held my inert mutant scaffolding.

**8. NOTE. One unnamed number may be both x and y of one point**, at both doors. Confidence: sure. DEMONSTRATED.
- `SetParam(centre y, Formula::var(x0))` is accepted, where `x0` is the point's own unnamed x.
- It is consistent, since one definition is one reader. But writing "centre x" then also moves y, and no message says so.

**9. NOTE. `ProfileProgram::reads` and `ProfilePayload::reads` were removed and the body does not mention it.** Confidence: sure for the removal, likely that nothing called them. BY-INSPECTION. The doc of the first described the check a loft or sweep section makes before embedding a seed as a constant.

**10. NOTE. Python's `VarDecl.__repr__` prints `VarDecl.point2(x, y)`**, a constructor Python does not have (`pncad-py/src/py/doc.rs:4621` is the only match). Confidence: sure. BY-INSPECTION.

## 3. The claims

1. **No geometry moved: held as far as checked.**
   - I expanded each point back into its two numbers in five re-pinned files, at both revisions, and compared node by node. All were equal: `golden.cad` 19 nodes, `die_tool` 14, `die_composed_tour` 31, `plate_param` 9, `gallery_ring` 3.
   - I did not redo the body's digest comparisons. The `each_pip_moved…` refusal ("side-mixed" where the pin says "hole loop") is still open in the body.
2. **Every point argument is one read: held.** By reading, and by `golden/slot_tables.txt`. `AtX`/`AtY` stay scalar, as stated.
3. **A shared point is one value: FALSIFIED** for split and inline (finding 1).
   - It holds for edits, save, load, replay, `SetProgram`, deleting `w`, deleting `c`, and undo in the viewer.
   - Equal points are not merged; that is by reading.
4. **Unnamed point has one reader; malformed shapes refuse typed: held at load.**
   - Refused: a length at the centre, unminted ids, a self-reading point, three coordinates, the old two-number form, a named point removed.
   - The self-cycle also refuses at the edit door, but no test holds it (finding 6). Finding 3 is the exception on kind.
5. **Number listing.**
   - (a) No double counting: held. A hole's distance to an outer corner through `c = (w, …)` gives one sensitivity entry, −0.685364699004991, equal to the closed form.
   - (b) A write moves every reader: held. That it is *reported so*: **not met**. The edit's record names no reader, which the body admits. `Doc::var_readers` answers on request.
   - (c) An unwritten point lists none: held for a deleted `c`.
   - The departure from Q6 is stated, reasoned and within Q6's principle. The mapping is derived in one place and never stored.
6. **Coordinates keep expressions, units, variables and names: held** for expressions, names, variables, sensitivities and diagnostics. Unit rewriting was read only. Range walks were read and not run with a shared point.
7. **Save, load, replay: held.** The previous centre form refuses as unreadable with the regenerate recourse, which is the repo's rule.
8. **Tests can go red: partly.** 12 planted faults were killed:
   - the scope check gone, or gone at one door (3);
   - x and y swapped in the address, or in the resolver (2);
   - the load shape check gone; y's refusal reported at x; the fresh table lost;
   - the three block rules, and the reader census.

   Six survived:
   - `check_definition` ignoring points;
   - `point_bit_eq` always true;
   - `deleted_reads` without its point arm, which the body says was lost once and restored;
   - `PointArg::arrival` as the identity, so a fused step's second arc is addressed as its first;
   - `resolve`'s continuous-only test ignoring a re-minted point;
   - `node_exprs` omitting coordinates (possibly equivalent; I did not settle it).

   `kept_none` is caught by my probe `doors_over_a_shared_point`.
9. **Later units fit: likely, by reading.** `Pose2Def` takes new arms, and an unwritten form lists no numbers. The place that will hurt is `written_point`/`relined`: carrying by copying the written form is finding 1's cause, and each new form meets it again.

## 4. Deviations from the spec

- **Reported:** the Q6 addressing, bare ids without an index key, no migration, the `LineShape` refusal, and the path editor's un-sharing (but wrongly, finding 2).
- **Silent:** un-sharing by split and inline (1), no point in a fresh table (4), paths never sharing (5), the removed `reads` (9).

## 5. Rubric

- **Idiom and structure: 4.** One seat, one definition and one derived address, reusing `Pose2Def` and the axis-line pattern. It loses a point for doubled role vocabularies and walks.
- **Test quality: 3.** The new module checks real behaviour at both doors, but has no split or inline row and leaves six faults alive.
- **Honesty of docs and comments: 4.** The body is unusually candid about what did not run and what is open. But "read and left alone" and the path-editor sentence are both wrong.

## 6. What using it showed

- **Bore about a named `c`:** easy to write, and one edit moves both circles.
- **Plate with a rounded corner whose arc centre is a hole's centre**, `ne = (w/2, 1)`: volume matched the closed form within 1e-9 at `w` = 4 and 6, and to the bit after save and load.
- **Taking one reader off, deleting `w`, deleting `c`:** each behaved sensibly. After `c` is deleted its coordinate slots vanish, so the only repair is writing the whole point.
- **Refusals** at the ordinary doors (wrong kind, un-naming a shared point, `SetVarValue` on a point) read well and their recourses work.
- **Friction:** a shared point must be declared in an earlier edit, since the fresh table will not take one. A person working by slot is never told that writing "centre x" moved another circle.

## 7. Style

Questions exercised: Q1, Q3, Q4.

**S1. Two vocabularies for one place (Q1). Matters most. Sure.** `editor-core/src/node.rs:412–419, 498–499`. A leg's end is `Coordinate { point: Target, along: X }` when a point writes it and `TargetX` when one coordinate does, with the same label. The viewer needs `end_respelled`, `writes`, `written_at` and `leg_role` (`viewer/src/sketch.rs:3817–3853`) to treat them as one. Class: every later consumer keyed by argument must know the pair.

**S2. The incoming/arrival rule is written three times (Q1). Matters most. Sure.** `PointArg::arrival` (`node.rs:350`), `twin` in `program.rs:2101`, and `twin` in `viewer/src/widgets.rs:2845`. The first is the one whose fault survived. Nothing makes them agree.

**S3. Parallel walks of points and numbers (Q1). Likely.** `program.rs` 1068–1100, 2408–2439 and 4562–4597 hold `rows`, `rows_mut`, `args`, `args_mut` and `read_rows_mut` over the same steps, with a trait default beside the implementation. `Pose2Def` adds `scalars`, `scalars_mut` and `try_map`. Each lists the same arms in an order the others must match.

**S4. "Line" names now cover points (Q4). Matters most. Sure.** `LineFault`, `SnapshotError::LineShape`, `first_line_fault` (`persist/check.rs:712`), `line_shape_fault` (`pose2.rs:538`) and `relined` (`refactor.rs:947`) all handle points. `pose2.rs:388` has a `LineFault` say "write a point's coordinates as lengths". `refactor.rs:3333` still says "a line crosses with its reader", and points are where that carry goes wrong.

**S5. A comment on `SetProgram` no longer matches (Q4). Likely.** `edit.rs:11177` says every argument is checked "in program order … the first argument that does not hold refuses". `rows` there holds numbers only, points are lowered elsewhere, and a loop's points come before its numbers.

**S6. The module header claims more sharing than exists (Q4). Likely.** The header of `pose2.rs` says a point is read by "a step of a profile or a path" and scoped to "one profile's" coordinates. It never says a path shares with nothing, which is finding 5's gap.

**S7. One recourse string in two places (Q1). Sure.** "write a point's coordinates as lengths" is at `pose2.rs:388` and `edit.rs:5471`, one per door.

**S8. A repair written twice (Q3). Unsure.** `program.rs`, `resolve_written_loops` and `stored_loop` each thread a `RefCell` through two closures to collect one error. It reads as working around `try_map` taking two callbacks.

## 8. What I ran, and what I did not

**Ran:** nine probes in `editor-core` and one in the viewer; 18 planted faults against the new module, with the nine it missed rerun against the `editor-core` fast set; the five-file comparison with the base. I read the `src` change in all four crates and sampled the re-pins.

**Did not get to:**
- the slow set, any ε but the default, clippy and the doc gate;
- the Python suite (I did not exercise Python at all), `demos/`, and the wider `pncad` and viewer suites;
- a range probe and a unit rewrite with a shared point;
- split of a point shared by two nodes, one inside the cut and one outside;
- the mint, `asm2b`, `msolve14` and `m10` digest re-pins, beyond reading them.

My build target is deleted, and the clone is clean on the probe branch.
