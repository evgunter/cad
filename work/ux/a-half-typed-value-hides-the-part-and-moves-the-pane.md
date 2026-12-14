---
id: a-half-typed-value-hides-the-part-and-moves-the-pane
kind: issue
title: a half-typed circle that crosses the outline fails the profile, the part vanishes, and a status block pushes Remove loop under the next click
status: closed
opened: 2026-12-11
priority: P1
cost: M
closed: 2026-12-14
pr: 9033
branch: ux/editing
---

## Finding

Driven (exploratory drive 1, main 17cbe570a6, 1400 × 900): plate profile,
`Add circle loop`, click the circle's x field, type `30 mm`, Enter, then
click the y field.

- The default r = 12.5 mm circle moved to x = 30 crosses the outline, so
  the profile fails, the extrude "has no picture" and the plate vanishes,
  rather than being drawn as it last was.
- A ~48 px status block is inserted above the loop rows, so the click
  aimed at y lands on loop 1's `Remove loop` and deletes the hole. Nothing
  says the click went elsewhere.
- The author must edit fields in a "valid at every step" order (radius
  first).
- Keyboard focus sits visibly on `Remove loop` after selecting a profile.

This is the-viewport-moves-under-the-pointer's twin in Properties, with a
destructive button in the landing spot. Wanted: the status does not
reflow the rows above the pointer (reserve its place, or put it below),
and a failed node keeps its last good picture, marked as stale.
Sites: status rows in `crates/viewer/src/pane/properties.rs`; per-field
commit of profile edits.

## The vanishing half is a design question, not a viewer change

The reflow half is fixed on `ux/editing` (`pane::hold`, which holds
every block that arrives or leaves above the pointer in the Properties
pane: the status, a refused entry's sentence, `Close loop`).
Keeping a failed node's last good picture is not a small viewer change,
because it reverses a stated rule rather than filling a gap:

- `crates/viewer/README.md`, "An index covers the bodies it drew, and a
  refused one draws nothing": a node whose build refuses gets no part,
  no ids and no window in `PickIndex::build`, "so … a failure takes away
  its own picture and no other"; and "An older picture stays only while
  a build is in flight, or after a canceled evaluation".
- `ViewerApp::sync_scene` (`app.rs`) draws only bodies the landed run
  produced (`world::Picture::showing`); nothing keeps a mesh per node
  across runs to fall back on, so a stale picture needs a per-node mesh
  cache and a stale tone in the renderer.

`a-failure-reads-in-kernel-vocabulary`'s design (merged with #8951)
draws a stand-in in a failed node's place — "showing Extrude 1 in place
of Fillet 1", the failed node's input body. An extrude whose profile
failed has no input body to stand in, so this case is outside that rule
as written: either the stand-in rule extends to "the node's own last
good body", or the plate vanishes by design. What a ruling has to settle: whether a failed node's body may be drawn
from an earlier run at all, and if so, whether it is pickable (a pick
against it resolves into a run that no longer has it, which
`pickcache::unindexed` today refuses wholesale), how it is marked
stale, and when the stale copy is dropped (the next success, an undo,
a delete of the node). Until then the plate still vanishes while its
profile is invalid, and the profile's outline (the editor's preview)
is all that stays drawn.

The vanishing half is carried by `a-profile-edit-that-fails-lands-anyway`
(PR #9035's D3, built on `ux/failed-profile-loops`), not by this row.
