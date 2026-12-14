---
id: a-profile-cannot-be-re-seated-on-a-datum
kind: issue
title: a part cannot be built on a datum: no profile can be started on one, nor an existing profile put on one
status: closed
opened: 2026-12-13
priority: P0
cost: M
refs: [the-revolve-axis-is-not-drawn, new-plane-ignores-the-picked-face]
branch: ux/draw-on-datum
closed: 2026-12-14
pr: 9164
---


## Finding

Split out of `the-revolve-axis-is-not-drawn` (2026-12-13): the half of
that row that waits on nothing. Ev made a revolve and found no way to
put its axis on a datum afterwards. Under #8952 a 3-D datum reaches a
revolve's axis through the frame its profile is drawn on, so putting
an existing profile on a datum is what makes that possible, and it
moves every reader of the profile with it.

## What to build (from the row's Design, ratified on #8952)

The profile's frame is one `Frame` read,
`ProfileProgram::on: Option<DrawnOn>` (`crates/editor-core/src/program.rs`),
and editor-core already evaluates a profile drawn on a datum
(`frame_datum`, `crates/editor-core/src/eval/wire/pose.rs`). Two cases:

- **From a face to a datum** is viewer work. The `Frame` slot is
  re-picked through the generic Re-pick tool, which writes the slot
  door's `SetParam` (`repick_write`, `crates/viewer/src/combine.rs`).
  Its seat (`FaceRole::DrawnOn`, same file) takes faces only, so it
  learns to seat a datum (whose output is a `Frame`, the slot's kind),
  and the tool gets the **Draw on…** name and a list of what moves
  (every reader of the profile). A profile that traces faces of the
  old face's body keeps those reads; whether they still stand on the
  datum is the slot door's frame rules' call (`check_written_node`).
- **From free to a datum, or from a frame back to free**, needs an
  editor-core door. A free profile has no `Frame` slot to re-pick,
  `on` is written only when the profile is inserted, and `SetProgram`
  cannot carry the plane by construction (DM6, its `compile_fail`
  doctest in `crates/editor-core/src/edit.rs`). The door writes `on`
  whole, through `check_written_node` as the slot door does.

Clicking a datum in a revolve's axis pick is the later half (the
revolve row, parked on SELFREF U7); this row is the re-seat it leads
to.

## Evidence: a profile cannot be started on a datum either (exploratory drive 2, 2026-12-13)

The brief "a plane placed off a face, a profile on it, an extrude, then
moved by moving the datum" could not be made at all from the GUI:

```text
click "Add feature"
click "New profile"
click "Add rectangle loop"
click "Extrude*"
click "Zoom to fit"
vclick 0.466 0.465            # the box's top face
click "New plane"             # Datum 1, at the origin (new-plane-ignores-the-picked-face)
clickat 1060 697              # slide along z value
key A ctrl
type "5 mm"
key Enter                     # the datum now stands 2 mm above the top
click "New profile on a face…"
click "use the picked face"   # with Datum 1 selected
```

The `on` row stays `none picked`; hovering the button says "click a
face in the viewport first", and the form "no face to draw on picked
yet: click one in the viewport". With Datum 1 selected, `New profile`
instead draws the new profile on the world XY plane, coincident with
the box's bottom and hidden by it (`a8a.png` of the drive: a faint line
along the bottom edge). No other door seats a profile on a datum. Since
the re-seat this row builds is the only way onto a datum, a
datum-based part cannot be authored at all until it lands; by the
bands (Ev, 2026-12-10) that reads as P0, and the row should also cover
the creation path (`New profile on a face…` accepting a datum, or
`New profile` drawing on a selected datum).

## Re-banded P0 (2026-12-13)

Drive 2 found no way to start a profile on a datum either, so a
datum-based part cannot be authored at all: P0 by the bands ("something
the GUI cannot author at all"). The row now covers the creation path
too. The one seat that takes a face to draw on (`FaceRole::DrawnOn`)
learns to take a datum. The profile-on-a-face form then accepts a
picked or selected datum. The **Draw on…** re-pick does too.
