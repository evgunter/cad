---
id: a-datums-landed-mate-reads-as-unpicked
kind: issue
title: a datum's first mate, once it lands, reads 'to: none picked' and 'no mate 1 to picked yet' though the bundle holds it
status: closed
opened: 2026-12-13
priority: P2
cost: C
branch: ux/said-at-the-button
closed: 2026-12-23
pr: 9989
---


## Finding

Found driving `new-plane-ignores-the-picked-face` (PR on
`ux/draw-on-datum`). Extruded plate; select `"Extrude 1"`; `New
plane`; click the plate's top face. The datum's bundle takes the plane mate and the
datum is drawn on the top face, but the editor's panel then reads
`mate 1 … on: the datum's xy plane; to: none picked` and `Place: no
mate 1 to picked yet`, as though nothing had been picked. A person
reading the panel picks the face again.

Where: `PlacementEditor::landed` (`crates/viewer/src/placement.rs`)
keeps a datum's row focused (`kept_focus = datum || …`), and the panel
line is `PlacementEditor`'s row said by `place_tool_ui`
(`crates/viewer/src/pane/create.rs`). The same panel after New plane
with a face already selected (the row's first pick, as the fix for
`new-plane-ignores-the-picked-face` feeds it) reads the same.

A second defect beside it: the placement editor's panel sits inside
the `Assemble parts` section, folded by default, and the editor offers
its draft only from that panel (`place_tool_ui`,
`crates/viewer/src/pane/create.rs`). The same PR opens the section when
New plane / axis / frame opens the editor (`Tools::reveal_placement`);
Properties' `edit placement` (`placement_editing_ui`,
`crates/viewer/src/pane/properties.rs`) still opens the editor into a
folded section, where nothing on screen says it opened and nothing it
holds is offered.

## Closed (2026-12-23)

PR 9989. The first half was gone from main by then, for every flat and round
face tried, and is pinned. The second was a tool opening behind the View tab:
whatever a person asks for now comes to the front.
