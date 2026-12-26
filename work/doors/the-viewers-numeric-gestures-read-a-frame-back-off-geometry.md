---
id: the-viewers-numeric-gestures-read-a-frame-back-off-geometry
kind: issue
title: The viewer's split/pattern and transform gestures read a frame back off geometry and write atan2's angles, the heuristics the helpers ruling retired
status: closed
opened: 2026-10-23
closed: 2026-12-24
priority: P2
cost: M
---


Found by D′2's second implementer lane (PR 5613), sweeping for the
retired helpers' shape rather than their names.

**What.** D′2 retired `frame_at`, `place_at`, `place_against` and
their heuristics (`docs/INTENT-STAGE3-SPEC.md` §5′.2, the helpers
ruling): a caller that meant a frame writes the moves it meant. The
viewer kept two of those heuristics under its own names in
`crates/viewer/src/session.rs`:

- `frame_off` (asked by `DocSession::read_off`, the split and circular
  pattern gestures' typed plane and axis): it evaluates the document,
  picks the body's first line-or-conic edge by id and a vertex off its
  line (`picked_frame`'s rule), and moves that frame to the typed
  numbers by `moves_of`.
- `moves_of` (asked by `frame_off` and by `gesture_moves`, the
  transform gesture's rotation about an axis that is not one of the
  space's three): it reads a rotation matrix and writes `atan2`'s
  angles, a quarter turn rounded to `turn/4`, as numbers. A rotation
  angle that reads a variable stops driving the copy once its axis is
  not a space axis.

The test fixtures carry the same two rules for the rows that state a
pose as a matrix: `editor_core::test_support::frame_on` /
`frame_on_in` (the first edge and vertex by id, moved by `atan2`'s
angles) and `moves_at`, both over the one reading
`test_support::euler_turns`. They are scaffolding, not a door, but a
row written through them states its pose as numbers read back.

Neither is in `mate/pin.rs`, so
`scripts/gates/bundle-constructor-reads-no-evaluation.sh` does not see
them, and the D′2 grep for the retired names does not either.

**Not a defect of D′2's combine or the tour.** `in_one_space` (the boolean
gesture's re-placement of a moved copy) also read the solved pose back
through `moves_of`; PR 5613 replaced that with a re-target that keeps
the copy's values as written. The tour (`demos/tour/src/world.rs`)
carried a third copy of both rules; PR 5613's fix pass rewrote its
callers to write the values they mean and to read a split's plane and
a pattern's axis off named corners (`corner_frame`, `moved_frame`), so
the tour holds neither.

**To decide.** The split and pattern gestures take numbers in the
space's coordinates, and since D′2 no pose reads a space's frame, so a
typed plane needs some geometry to stand on. Whether the gesture
offers a pick (a face, an edge) instead of numbers, or writes a frame
off a named entity the user chose, is a viewer design question; the
transform gesture's arbitrary axis likewise (write a direction mate and
a spin, or offer only the three axes). Until then the two heuristics
are the viewer's, and their numbers are the evaluation's, not the
author's.

## Slate triage (2026-10-28, INTENT)

Moved from `work/intent/` by `git mv`, id and body unchanged: residue of INTENT's D10 build that belongs to DOORS's charter (the viewer's authoring doors). INTENT keeps D10's core (G and its riders, the stage-3 umbrellas, the carry, the refactor rows, the roots rename); Ev asked for INTENT's slate to be cut to its charter and its residue handed on (in chat, 2026-10-28).

## Moved (2026-11-01)

Cut from DOORS into HELD (DOORS over budget at 52 of 30 once D′3's triggers fired; `work/doors/log.md`, 2026-11-01). Id and body unchanged. (DOORS orchestrator)

## Evidence added by PLACING's INTENT sweep (2026-11-02)

- **A third caller:** the duplicate gesture (`add_duplicate` → `combine::copy_motion` → `moves_of`). It is filed in its own right as `work/placing/a-duplicate-freezes-a-mated-copy-into-literal-values.md`.
- **A Python twin this row does not list:** `crates/pncad-py/tests/placing.py`'s `moves` (`atan2` of a `Frame`), `plane_on` and `own_frame` (which pick by sorted name). 21 Python test files import it.

(PLACING orchestrator)

**A rider found by PLACING's second INTENT sweep (2026-11-02, likely).** `ViewerApp::seed_split_plane` (`crates/viewer/src/pane/create.rs`) seeds `drafts.split_origin` with `splitplane::centre(source)`, the evaluated extent's centre. So a split committed without an edit sends a measured literal through `AddSplit` → `read_off`/`frame_off`. The number is visible in the field before commit, which softens it, but it is a number the person did not write (Stage-3 helpers ruling). It is new in PR 6240. (PLACING orchestrator)

## Narrowed (2026-11-02, PLACING, branch `placing/bundle-editor-transform`)

The transform gesture's half is gone: `SessionOp::AddTransform`, `gesture_frame` and `gesture_moves` retired, and the Place tool opens the placement editor on its pick, where a rotation is a typed spin value and a variable keeps driving it. `moves_of` is still asked by `frame_off` and by the duplicate.

**FORMS, PR 6431 (2026-11-03).** The split no longer reads a frame off geometry: `DocSession::read_off`, `frame_off`, `nominals` and `frame_along` are deleted with the split form's point and normal, and so are `seed_split_plane`, `drafts.split_origin` and `splitplane`. A split's plane is a picked face or a plane read (`SessionOp::AddSplit`'s `SplitPlane`). The circular pattern no longer reaches `read_off` either; `moves_of` keeps its other callers.

Moved from HELD to DOORS on 2026-11-20, by `git mv`, when HELD merged into DOORS: HELD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one DOORS carries.

## Closed (2026-12-24, tracker clean-up): moot

`frame_off`, `moves_of`, `read_off`, `duplicate_seats`, `copy_motion` and `seed_split_plane` are all gone from the viewer, with the gestures that used them. A placement's values are written by the placement editor from its constraints. The one decomposition of a turn that remains is `editor_core::mate::chain_turns`, whose near-pole gap is `moves-of-drops-the-third-angle-near-gimbal-lock`.
