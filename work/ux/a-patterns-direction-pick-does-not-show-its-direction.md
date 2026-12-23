---
id: a-patterns-direction-pick-does-not-show-its-direction
kind: issue
title: the pattern tool lights a picked edge or face but not the direction or axis it takes of it
status: closed
opened: 2026-12-22
priority: P2
cost: E
branch: ux/foot-captions
closed: 2026-12-23
pr: 10006
---


## Finding

Found sweeping for siblings of `a-coaxial-mate-has-no-visible-path`. A
pattern's direction or axis can be read off a picked edge or face
(`DocSession::picked_heading`, `crates/viewer/src/session.rs`): an edge's
line or axis, a flat face's normal, a round face's axis. The picture
lights the picked entity and says nothing of which of those was taken.
On a ring or an elbow the axis is the whole bend's, standing clear of
the face, as it is for a mate.

## Fix

Draw it as a mate row's is, before the click and while the seat holds
it: `marks::given` of the picked entity, `Gives::Direction` for a row
and `Gives::Axis` for a circle. The pattern tool has no list of pairs
today; `marks::Paired` takes any.

## Driven, 2026-12-23: not reproduced

On main at 53596a168, `examples/drive.rs`, an elbow tube in an otherwise
empty document, then *Combine › Pattern tool…*:

- A click on the tube's flat end, or its wall, seats the body: the line is
  "patterned body: Tube 1". No direction or axis is asked for, and none
  is held.
- *Commit pattern* lays its copies along x.

So the picture has no picked direction to show. `pattern_tool_ui`
(`crates/viewer/src/pane/create.rs`) passes `PatternDirection::Axis`
only; `PatternDirection::Edge` and `::Face` are made in tests alone.
What the finding asks is carried by `the-pattern-tool-asks-nothing`,
which decides whether the form asks a direction at all.

Split and mirror do take a plane of a picked face, and do not draw it:
`split-and-mirror-do-not-draw-the-plane-they-take`.

## Closed (2026-12-23)

Not reproduced, as above: the pattern tool picks no direction. What the form
should ask is `the-pattern-tool-asks-nothing`.
