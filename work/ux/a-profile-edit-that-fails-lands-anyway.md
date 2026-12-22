---
id: a-profile-edit-that-fails-lands-anyway
kind: issue
title: a failed profile draws nothing, so a half-typed circle takes the part off the screen with nothing left to see
status: closed
opened: 2026-12-12
priority: P1
cost: M
branch: ux/failed-profile-loops
closed: 2026-12-14
pr: 9163
---

## Finding

Driven: add a circle to an extruded plate's profile and type its x
before its radius. The circle crosses the outline, the profile fails at
evaluation, and the plate vanishes until the next field is typed, with
nothing drawn in its place once the editor is closed.

The edit landing is the rule working: on PR 7075 Ev ratified
`[recipe.doors]` (a door refuses only what no values make valid) and
approved that a crossed profile's edit lands and "the outline goes red
until you drag it clear, which is also what lets you fix two
interacting values in either order". The outline going red was never
built: a profile that has failed in the document (from the editor, a
variable, a script or a file) draws nothing, because `sketch::drawing`
gives `None` for a profile with no value, and the stand-ins
(`Picture::stands_in_for` in `world.rs`) cover bodies only, so an
extrude over a failed profile draws nothing either.

## Design (PR 9035)

The README's stand-in paragraph and GUI-DESIGN GQ2 state it: a failed
profile stands in as the loops it writes, drawn where the document puts
them in the stand-in mark, as far as they got where a step itself
failed, with the failing place lit and the failure's callout at it;
clicking them selects the profile. The loops are kept by the evaluation
beside the refusal rather than replayed in the viewer.
`NodeErrorKind::site` is empty for profile refusals; the two
`SegmentRef`s of `ProfileError::NonSimple` are enough to light first.

Notes for the unit:

- While the editor is open and nothing in it waits, the viewport draws
  the document's drawing (the evaluated loops, or this stand-in), not
  the editor's replay: `Drafts::edited_in_place` draws the replay
  today even when the draft equals the document (`app.rs`, beside
  `door_loops`).
- The doc comments on `ProfilePreview::invalid` ("The commit door
  still refuses it"), `PreviewHold::tone` and the enum's "Why a drawn
  preview holds the commit" in `crates/viewer/src/sketch.rs` have been
  false since PR 7116; correct them with this unit.

Not in this row: dragging a variable through an invalid range (drive
it first, then file it); the placement editor's own hold, which
predates `[recipe.doors]` (`placement-hold-predates-the-door-rule`).

## Approved (Ev, PR 9035, 2026-12-13)

Ev approved the revision ("sounds great!", 15:08Z): D3 alone. A
failed profile draws the loops it wrote, its failing place lit and the
failure's message at it. D1 (holding a failing edit as a draft) and D2
(the draft's lifetime) are withdrawn. An edit the door takes lands as
its own undo step, under `[recipe.doors]` (PR 7075). D3 is being built
on `ux/failed-profile-loops` (PR 9163).
