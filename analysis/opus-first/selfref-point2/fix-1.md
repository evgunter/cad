# U1 (PR 11480): the fix pass

Both reviews of `eba1e819d4` are in. Verdicts: APPROVE-WITH-FIXES and
NOT-MERGEABLE-AS-IS, on the same two MAJORs. Both call the representation sound.
This is the adjudicated union. Where a finding has a probe, it is on
`selfref/selfref-review-r1` (`crates/editor-core/tests/selfref_review_r1.rs`,
`crates/viewer/tests/profile_edit.rs` `r1_…`) or `selfref/selfref-review-r2`
(`crates/editor-core/review_r2/probe.rs`). Fetch both by name. Take the probes that
are worth keeping into the ordinary suites, under names that say what they pin and
with no review tag; do not merge the branches.

You may push from now on.

## Must be fixed

1. **Split and inline part a shared point** (both, demonstrated). You have it. Also
   test the case neither reached: a point shared by two nodes, one inside the cut
   and one outside. Say in the body what happens there.
2. **The path editor refuses a one-coordinate move of a named point** (both,
   demonstrated: `SharedVarNeedsName` on an anonymous coordinate).
   `carry_unmoved` in `viewer/src/session.rs` keeps the unmoved coordinate as a
   read of a number that the point still holds. A kept coordinate may read its
   variable only where the point goes with the step (it is unnamed, so this was
   its one reader) or where that variable is named. Otherwise it writes what the
   definition says (the committed formula). Test a point with one reader and with
   two, and a coordinate that reads a named variable. That a moved step leaves a
   named point stays as the filed row has it; correct the row and the body.
3. **The edit door takes a dead number as a point** (`lower_operand2`'s `kept` arm
   returns before the kind check). Check the kind of what is kept, and look at the
   other direction (a dead point at a number's slot).
4. **A `Point2` in an edit's fresh table is refused as "a source"**, with a recourse
   that cannot be followed. Admit it if the table can hold it in a small change: a
   person should be able to declare a shared point in the edit that first reads it.
   If it cannot, refuse it as what it is, with a recourse that works.
5. **`PointElsewhere` tells a path's reader to draw the two on one frame**, which
   `share_coordinates` does not admit for a path. The refusal, `pose2.rs`'s header
   and the body say that a path shares its points with nothing else.
6. **Faults that no test catches.** Add rows that go red for each: `check_definition`
   ignoring points (a point defined by itself, at the edit door); `point_bit_eq`
   always true; `deleted_reads` without its point arm; `PointArg::arrival` as the
   identity; `resolve`'s continuous-only test ignoring a re-minted point;
   `written_operand` writing a named point in place. Plant each once and see it red.
7. **Python's `VarDecl.__repr__`** names a constructor that Python does not have.

## The structure

8. **One address for one place.** `StepArg::TargetX`/`TargetY`/`Target2X`/`Target2Y`
   and `Coordinate { point: Target | Target2, along }` name the same coordinate of
   the same leg's end and print the same label. Retire the four: a target that
   writes one coordinate is addressed `Coordinate { point: Target, along: X }` too,
   and `Coordinate`'s doc says that its number is the point's definition's, or the
   program's own where the step writes one coordinate alone. Then `end_respelled`,
   and what else in `sketch.rs` reconciles the two, goes. If you meet something
   that needs the two apart, stop and tell me what it is.
9. **The arrival twin once.** `PointArg::arrival`, `twin` in `program.rs` and `twin`
   in `viewer/src/widgets.rs` are one rule.
10. **Lowering by address and not by order.** `lower_loops` lowers the points first
    and hands them back by position (`points.next()`, `unreachable!`). Key it by the
    step and `PointArg` that the closure already gets.
11. **Names.** `LineFault`, `SnapshotError::LineShape`, `first_line_fault`,
    `line_shape_fault` and `relined` now speak of points as well, and a person who
    reads the refusal is told that a line is malformed. Rename them for what they
    cover. The U3 lane builds on these, so do this first, push it by itself, and
    tell me the commit.
12. **The row walks and the role tables.** `rows`, `rows_mut`, `args`, `args_mut` and
    `read_rows_mut` list the same arms in an order the others must match, and the
    `*_roles!` macros repeat what each `try_map_slots` says. Derive one from another
    where it is a simplification. What does not come easily is a row on
    `work/selfref/`, with what you tried.
13. Small: the block rule for a point's seat in `repetition.rs` is written for
    `Node::Profile` alone, so ask the question of any node that holds blocks; the
    recourse "write a point's coordinates as lengths" has two copies; `VarDecl::kind`
    and `dim` are two matches over the same variants; the `SetProgram` comment on
    the order of checks; stale role names in `display_contract.rs` (a forbidden word
    that can no longer appear), `edit_recorded_notation.rs`,
    `switch_program_vocabulary.rs` and the pydoor row on the polygon door;
    `VARIABLES.md` VR3's list of definitions has no written point;
    `Doc::the_slot_reading`'s doc for a point read twice.

## In the body

14. The removed `ProfileProgram::reads` and `ProfilePayload::reads`. "Read and left
    alone: split and inline" is wrong. The verification section, at the new head.
15. **Condition 3, that a write which moves other readers is reported as such, is not
    met**, and I accept that for this unit: no edit reports it for any shared
    variable. File it on `work/selfref/`: a write at one reader's coordinate moves
    the point's other readers, and nothing tells the person; the slot door does
    this and `SetVarValue` on a name does not surprise. Name the row in the body.

## Argued down, so do nothing

- A free profile's copy refuses `PointElsewhere`: right by Q4.
- A point of three ids refuses as a parse error: no door writes one, and every fixed
  pair in a file refuses so.
- One unnamed number as both x and y of one point: one definition is one reader, and
  the person wrote it.
- `split_pinch_keeps::the_kite_moats…` red in a one-process run: nextest isolates it.
- Exposing sharing in the viewer: a later unit's.

## Working

Order: item 11 alone, then 1 and 2, then the rest. Commit and push after each piece.
The machine has 45 GB free and now two lanes, yours and U3's; heavy cargo stays under
the slot. Merge `repeat/start` if it has moved. No model names and no co-author
trailers, as before. When the fast set of the four crates, clippy, the doc gate and
the demos' check pass at the head, tell me: I then take the PR out of draft so that
hosted CI runs the Python suite and the rest. Report as before, at most 150 lines,
with each item above by its number: done, or not and why.
