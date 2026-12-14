---
id: the-placement-editor-offers-only-while-its-panel-is-drawn
kind: issue
title: the placement editor offers its draft only while its panel is drawn, so a draft held out of sight is never written
status: open
opened: 2026-12-13
priority: P3
cost: C
---


## Finding

From the FULL review of PR 9164 (`ux/draw-on-datum`), choice 6. The
placement editor offers its draft to the document only from its panel
(`place_tool_ui`, `crates/viewer/src/pane/create.rs`, which calls
`PlacementEditor::offer`). A change made to the draft while the panel
is not drawn, such as New plane feeding a selected face to the datum's
first row (`Tools::datum_made`), is therefore not written until the
panel is drawn again.

Before `ux/inspector` (PR 9151) the panel sat in the collapsed
`Assemble parts` section. New plane's datum then stayed unseated until
a person opened the section, and nothing on screen said the editor had
opened. PR 9164 first forced that section open as a stopgap. The
inspector draws the open tool's panel in its first rows
(`open_tool_ui`), so the symptom is gone. The cause is not: an offer is
a frame's side effect of drawing a panel (G1). Wanted: the app offers
the open editor's settled draft from its frame loop, whatever is drawn.
