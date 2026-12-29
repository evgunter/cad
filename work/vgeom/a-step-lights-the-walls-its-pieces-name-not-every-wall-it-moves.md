---
id: a-step-lights-the-walls-its-pieces-name-not-every-wall-it-moves
kind: issue
title: A profile step lights the walls its pieces name, not every wall its numbers move
status: open
opened: 2026-11-25
priority: P2
cost: E
design: true
---


`marks::step_focus` (`crates/viewer/src/marks.rs`) lights the walls over
the pieces the profile attributes to a step. The profile attributes a
run to the earliest step whose piece lies on it
(`crates/profile/src/structure.rs`, `Piece`'s "drawn as one segment with
an earlier piece on the same carrier"). So on the profile crate's
filleted square, the four fillet steps light 3, 2, 2 and 1 walls
(`crates/viewer/tests/focus_highlight.rs`,
`each_fillet_step_lights_its_own_arc`, which pins those counts). Editing
the radius of the last fillet moves both tangent walls beside its arc,
and lights neither of them.

The question: should a held step light every wall its numbers move (its
arc and both trimmed runs, which a radius edit changes), or the walls its
pieces name (what the names say it drew)? The second is what the names
carry today and cannot light a wall the step did not touch. The first
reads as "what this edit changes" and needs the runs a fillet trims,
which no name records per step. It is a viewer-behaviour choice; the
pinned counts go red either way it moves.

## Read 2026-12-26 (nothing run)

- Is the trimmed run recorded anywhere a viewer can read? `FilletDecision` (`crates/profile/src/structure.rs`) holds corner gates, survivor counts and fit signs, and no segment index or neighbour. `step_focus` reads only `ProfileEdgeRef::Piece` steps off the names (`swept_by`).
- By the type docs a fillet owns its run in and its arc (`RoleList`, `StepSpan`), so the run after the arc belongs to a later step by design, apart from the shared-carrier rule the row describes.
- `ReplayStructure` does say which segments each step drew (`spans`, `owned`). The two trimmed runs are likely the segments either side of the fillet's arc in the loop, so the first option could be derived from that order without a new name. It would need a segment-to-wall mapping, which `step_focus`'s doc says it deliberately does not consult.
