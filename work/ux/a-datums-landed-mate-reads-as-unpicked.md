---
id: a-datums-landed-mate-reads-as-unpicked
kind: issue
title: a datum's first mate, once it lands, reads 'to: none picked' and 'no mate 1 to picked yet' though the bundle holds it
status: open
opened: 2026-12-13
priority: P2
cost: C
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

(The editor sat inside the collapsed `Assemble parts` section, so
New plane's "then edit" half was invisible and its draft never
offered; the same PR keeps that section open while the editor is.)
