---
id: a-profile-stays-drawn-after-something-reads-it
kind: issue
title: A profile stays drawn after something reads it, where a body that something reads is left out of the picture
status: closed
opened: 2026-12-29
closed: 2027-01-02
pr: PRNUM
branch: ux/a-read-profile-leaves-the-picture
priority: P1
cost: M
---

## What Ev asked for

Ev, in chat, 2026-12-29: "profiles should have the same display rule as other
parts, namely, if something reads them they should get automatically
un-displayed (but can still be toggled in the view pane)".

## Today

- **A body** that another node is built from is left out of the picture by
  default, and its toggle in the View pane reads off. Turning it on shows the
  body where it stands (`crates/viewer/src/display.rs`, the module doc: "A
  body's toggle overrides the default picture").
- **An outline** has a toggle by the same key, but "the picture draws every
  outline whose value landed", so its toggle reads on until the author turns it
  off, whatever reads it. The state kept is only the ones turned off
  (`DisplayView::hidden_outlines`).

So each extrude, revolve or sweep leaves its profile's lines over the body made
from it.

## Wanted

- A profile that a node reads is not drawn by default, and its toggle reads off.
  Turned on, it is drawn as now. One rule and one kind of toggle for both, a show
  or a hide over the default.
- The rest of GQ2 (`crates/viewer/GUI-DESIGN.md`) holds for it as for a body: it
  is left out only while every node that reads it has a value. Where a reader
  failed, the profile is drawn, marked as standing in.
- A profile open in the editor is still drawn by its edit preview.
- What isn't drawn isn't picked, as with every hidden outline
  (`DisplayView::outline`). A tool whose seat takes a profile needs a way to one
  that a body has already used: say what it is (the View pane's toggle, the
  graph, or the seat showing them while it is open).

## To settle in the work

- **A sweep's path** is an outline of steps as a profile is
  (`crate::world::OutlineKind::Steps`), and the same rule fits it. Ev said
  profiles.
- **Datums** are drawn through the same lane (`OutlineKind::Datum`) and were not
  asked about. Leave them as they are, or ask Ev.

It would also cure a miss in `work/ux/edge-picking-is-unforgiving.md`: an
extrude's bottom edge that can't be picked where its own profile's outline is
drawn over it.

**Done when** the four points above hold, each with a driven test: made, read,
toggled back on, and with a failed reader.

**Band.** P1: a GUI defect that Ev reported.

## Closed (2027-01-02, PR PRNUM)

The picture works out which profiles and paths it leaves out beside the
bodies (`world::Picture::taken_outlines`): one that a node reads at a
shape seat (`seatclass::SeatClass::Shape`: a profile, a section, a path,
a screw's outline) while every such node has a value. Its toggle is read
by the one rule (`display::on_in`), so it reads off by default and a
click on it is a show. Where such a node has no value and none is coming,
the profile is drawn in the stand-in lane
(`world::Picture::outline_stand_ins`, drawn by `push_committed`).

- A sweep's path goes by the same rule, being read at a shape seat.
  Datums are drawn as before.
- The edit preview is drawn whatever the toggle reads, as before.
- A tool that takes a profile that a body already uses takes it from
  the recipe graph (G6: a box seats an open tool as a pick does), or
  from the picture once its toggle is on.
- Tests: `tests/read_profiles.rs` (made, read, shown, hidden again, a
  failed reader; a sweep's section and path; the same through the
  chrome) and `pane::viewport`'s lane test for the stand-in mark.

