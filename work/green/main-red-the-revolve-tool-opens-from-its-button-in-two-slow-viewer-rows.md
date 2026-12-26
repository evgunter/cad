---
id: main-red-the-revolve-tool-opens-from-its-button-in-two-slow-viewer-rows
kind: issue
title: Main red (viewer slow set): two rows find no tool open after the Revolve button
status: closed
opened: 2026-12-24
closed: 2026-12-24
---

Found by the lane on `ux/checks-off-the-window` (PR 10425), running the slow rows that its diff selects. Both are red on main's own head `da7c0ddbb8`, alone and with nothing beside them:

- `app::properties_pane_tests::every_tool_opens_from_its_activation_button` (`crates/viewer/src/app.rs`): "what each kind's button opened" reads `None` where it wants `Some(RevolveAxis)`.
- `app::properties_pane_tests::opening_a_tool_writes_nothing_whatever_is_selected`: "the premise, with None", the same `None` for `Some(RevolveAxis)`.

`cargo nextest run --profile ci --ignore-default-filter -p viewer --features app -E 'test(/every_tool_opens_from_its_activation_button|opening_a_tool_writes_nothing/)'` shows both. `08f81ce8d8` (Revolve opens a pick of the line it turns about) and `02ea608d0d` after it are the last commits to touch that tool. Not traced further: either the button no longer opens the tool with nothing to revolve, and the rows want that said, or it should.

## Closed

The button is right and the rows were stale: since PR 10292 Revolve waits for a profile to be selected. The first row selects one before it presses the button. The second presses it with each kind of thing selected, expects the tool open only where that is a profile, and still holds that no press writes to the document.
