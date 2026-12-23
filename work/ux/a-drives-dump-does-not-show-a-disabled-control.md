---
id: a-drives-dump-does-not-show-a-disabled-control
kind: issue
title: the drive's text dump prints a disabled control exactly as an enabled one, so a scripted drive cannot tell a control that is offered from one that is listed but greyed
status: closed
opened: 2026-12-13
priority: P3
cost: E
branch: ux/keyboard-menu
closed: 2026-12-23
pr: 10089
---


Filed by a filer lane for the UX orchestrator, 2026-12-13, from a design review's finding. Read in the tree at `3344c734d4`; nothing was run.

## Finding

`crates/viewer/examples/drive.rs` is how this program's rows are found (`work/ux/program.md`). Its `dump` and `dumpall` (`drive.rs:271-278`) print `Driver::dump` and `Driver::dump_all` (`crates/viewer/src/app/drive.rs:1032-1066`, `:1073-1101`). A line is the painting's rect and its text, plus clip and `hidden` in `dumpall`, and nothing else. Nothing says whether the widget behind the text is enabled.

`Landed` already records `ink`, the colour the glyphs were painted in (`app/drive.rs:76-81`, read at `:123`, `:150`), but neither dump prints it. `click` on a disabled control does not fail either: `click_at` (`app/drive.rs:857-878`) sends the press and settles. So a disabled control is found, clicked, does nothing, and the script carries on.

A drive therefore cannot tell "offered" from "listed but greyed". Two design reviews of exploratory drive 1 could not tell from its transcript whether the open document's Add button was live. That is the reviews' report; this lane did not check it against the transcript.

## Fix

Mark a disabled control in the dump (for example a `[disabled]` before its text), and give `click` and `expect` a way to fail on one (`click` refusing a disabled target, or an `expect-enabled "label"` command).

Unverified: where the enabled bit is best read. The ink of a disabled egui widget is probably its enabled ink faded by the painter, which is a signal only when compared with the enabled ink. egui's per-widget `WidgetInfo` (`enabled`), which reaches the output events and accesskit, would be exact if the driver can read it. Neither was tried.

## Priority and cost

P3: tooling that prevents silent mistakes, here in what a drive reports. E: a dump field and a refusal, once the read is chosen.
