---
id: numbered-placement-forms-draw-no-preview
kind: issue
title: the transform, pattern and sketch-on-face forms place geometry by typed numbers with no viewport preview
status: closed
opened: 2026-11-01
closed: 2026-12-24
priority: P2
cost: M
---


## Finding

Found by the sweep in PR 6240, which draws the split tool's plane while the tool is open (`splitplane::push_split_plane`, beside the revolve tool's axis, `pane/viewport.rs`). Three other forms place geometry from numbers the person types, and draw nothing of them before commit:

- the Place tool's translation and rotation (`ViewerBehavior::transform_tool_ui`, `pane/create.rs`);
- the pattern tool's linear step and circular axis (`ViewerBehavior::pattern_tool_ui`);
- the sketch-on-face form's distance and spin (`sketch_face_rows`).

Each is typed in the coordinates of a space the panel does not draw, which is the split's defect 1 (`work/chrome/the-split-tools-plane-is-typed-blind.md`). A preview for each can follow the split's shape: drawn under the copy the pick was made through (`Seats::through`, `PickIndex::drawn_map`), in the marks lane.

**FORMS, PR 6431 (2026-11-03).** The split tool's plane preview this row cites as its precedent (`splitplane::push_split_plane`) is deleted: the split form holds no typed plane, and a split's own evaluation is its preview (`crates/viewer/README.md`, "A create gesture commits the node").

## Closed (2026-12-24, tracker clean-up): moot

No create form types a placement's numbers now. The pattern tool commits a default count and a spacing measured off the body, and the values are edited on the committed node. The Place tool opens the placement editor, whose draft the viewport previews (`ViewerApp::placement_preview`). The sketch-on-face distance and spin are gone with `sketch_face_rows`; a profile is drawn on the face itself.
