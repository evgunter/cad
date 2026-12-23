---
id: which-keys-were-never-pressed-in-a-real-browser
kind: issue
title: The toolbar's keys have not been pressed in a real browser or on a Mac
status: open
opened: 2026-12-23
priority: P3
cost: E
---

## Finding

What the toolbar's keys do in a browser and on a Mac (`Control::keyed`,
`crates/viewer/src/app/keys.rs`) was read from eframe's source and driven
with made-up events. No one has pressed them in a real browser, nor on a Mac.
The tests stand in for a page with `Driver::in_page` and for a Mac with
`Driver::on_a_mac` (`crates/viewer/src/app/drive.rs`).

eframe 0.36.1 keeps a browser from acting on `,`, `O`, `P` and `S` alone
(`should_prevent_default_for_key`, `src/web/events.rs`). So the browser acts
on the others as well, where it has something of its own on them.

## What to try

In Chrome, Firefox and Safari, on the page the nightly builds:

- **Ctrl+Z, ⌘Z**: one step of the document, and nothing of the browser's. In
  Safari ⌘Z may also reopen the tab last closed. The table says that a
  browser gives this key.
- **Ctrl+Shift+Z, ⌘Shift+Z**: the same, for Redo.
- **Ctrl+Y** off a Mac: Redo, and no history window. On a Mac ⌘Y is taken to
  be the browser's, so the page should do nothing on it and should not say it.
- **Ctrl+N, ⌘N**: taken to be the browser's: a new window, and no New form.
- **Ctrl+O, Ctrl+S, Ctrl+Shift+S**, with ⌘ on a Mac: the page's chooser and
  download, and not the browser's.
- **⌘S twice with ⌘ held down between, on a Mac**: two downloads, since the
  browser does not say that S went up. **⌘S held down**: two, and not one
  for each repeat. A press and a repeat are told apart by the time between
  them (`REPEATS_WITHIN`), so the first repeat passes for a press, and on a
  Mac set to repeat slowly each one does.
- **⌘Z held down in a field, on a Mac**: it stops at the field.
- On a Mac outside a browser: **⌘S** twice with ⌘ held down between saves
  twice.

## What would close it

Each tried once, and `Chord::in_a_browser` corrected where a browser keeps a
key the table says it gives. If Safari acts on ⌘Z, the page prevents it.

## Band

P3: the buttons do all of it, and a wrong entry shows at the first press.
