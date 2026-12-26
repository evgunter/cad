---
id: quit-on-a-mac-may-close-the-window-without-asking
kind: issue
title: Quit (⌘Q) on macOS may end the app without asking about unsaved work
status: open
opened: 2026-12-23
priority: P1
cost: E
refs: [9887]
---

Found by the second read of PR 9887, from the source; **not run**: it needs a
Mac.

PR 9887 answers a request to close the window by asking where work would be
lost (`ViewerApp::answer_close`). On macOS the app's menu is winit's default
one, whose Quit item is bound to `terminate:`
(`winit-0.30.13/src/platform_impl/macos/menu.rs`, `quit_item`), and winit's
delegate implements `applicationWillTerminate:` and not
`applicationShouldTerminate:` (`app_state.rs`), the one that can refuse. So
Quit, the usual way to leave an app there, reaches the viewer as no close
request, and what no file holds is lost unasked. eframe leaves that menu on.

## Fix, to be tried on a Mac

`NativeOptions::event_loop_builder` can turn the default menu off
(`EventLoopBuilderExtMacOS::with_default_menu(false)`), and the viewer then
reads ⌘Q itself and asks the window to close, which goes through the same
question. Hide and Hide Others, which the default menu also carries, go with
it and have to be given back or given up on purpose. The README's sentence that
Quit from macOS's menu is believed not to ask goes with the fix.

## Read 2026-12-26 (nothing run)

Still open in the source: the native start in `crates/viewer/src/app.rs` sets
`options.event_loop_builder` only under `#[cfg(target_os = "linux")]`, for
WSL, and `with_default_menu` is nowhere in `crates/viewer/src`. The option
holds one builder, and the Linux one is compiled out on a Mac, so the two do
not collide.
