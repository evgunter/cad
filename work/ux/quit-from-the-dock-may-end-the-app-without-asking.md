---
id: quit-from-the-dock-may-end-the-app-without-asking
kind: issue
title: Quit from the Dock on macOS may end the app without asking about unsaved work
status: open
opened: 2027-01-02
priority: P2
cost: M
---


Read from the source while closing
`quit-on-a-mac-may-close-the-window-without-asking`; **not run**: it needs
a Mac.

The native viewer now starts with winit's default menu off and reads ⌘Q
as a request to close the window (`ViewerApp::quit_by_keys`,
`crates/viewer/src/app/leave.rs`), which asks where work would be lost.
The Dock's Quit, and a logout or restart that quits apps, do not come
through a menu or a key: macOS sends the app a quit Apple event, which
`NSApplication` answers with `terminate:`. winit's delegate implements
`applicationWillTerminate:` and not `applicationShouldTerminate:`
(`winit-0.30.13/src/platform_impl/macos/app_state.rs`), so nothing can
refuse it, and what no file holds is lost unasked.

## Fix, to be tried

Refusing `terminate:` needs `applicationShouldTerminate:` on the app's
delegate, which winit does not expose: a winit change upstream, or a
delegate method added through `objc2`, which needs `unsafe` in a crate
that forbids it. Find which first.

**Done when** Quit from the Dock over unsaved work asks, on a Mac, or the
row says why it cannot and the README says so.

**Band.** P2: no report from Ev, and ⌘Q, the usual way to quit, asks.
