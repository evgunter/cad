---
id: escape-does-not-close-the-add-part-chooser
kind: issue
title: Escape does not close the Add part chooser, and it can open over the toolbar
status: open
opened: 2026-12-13
priority: P3
cost: E
refs: [escape-does-not-close-the-checks-window, the-checks-window-covers-the-toolbar]
---

## Finding

Found by the sweep behind `escape-does-not-close-the-checks-window`
(ux/chrome-tail), which grepped `egui::Window::new`, `egui::Area::new`,
`Popup::` and `egui::Modal` over `crates/viewer/src`. Three floating
windows: Checks and Controls (`ViewerApp::checks_window`,
`ViewerApp::controls_window`, `crates/viewer/src/app.rs`) now close on
an Escape no field takes and are kept below the toolbar
(`floating_window_room`). The third, the **Add part** chooser
(`part_window`, drawn from `CreatePane::add_part_ui`,
`crates/viewer/src/pane/create.rs`), closes only on its Cancel or a
pick, and is not constrained, so like the Checks window before it, it
can open over the toolbar's controls.

Left out of ux/chrome-tail because `pane/create.rs` is being
restructured by ux/inspector at the same time. The fix is the same
two lines: `.constrain_to(room)` on `part_window`, and closing
`part_chooser` on the Escape that `ViewerApp::ui` already reads.
