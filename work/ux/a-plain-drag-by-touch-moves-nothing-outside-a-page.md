---
id: a-plain-drag-by-touch-moves-nothing-outside-a-page
kind: issue
title: Outside a browser's page, a finger's or a pen's plain drag does not move the view
status: open
opened: 2026-12-30
priority: P2
cost: E
design: true
refs: [orbit-and-pan-have-no-touch-gesture]
---

## What

On a native touch screen the toolkit makes a primary button of the first
finger, and of a pen, which Windows reports as a touch. `InputMap::DEFAULT`
(`crates/viewer/src/input.rs`) binds that button's drag only with Alt, to
an orbit. So a plain drag of a finger or a pen does nothing. Two fingers
pinch, by the toolkit's own reading, and neither tilt nor turn.

The reading of fingers that a browser's page has (`input::Touches`) would
serve there too. `pointer_events` (`crates/viewer/src/pane/viewport.rs`)
asks for it in a page alone, since the page on a phone is what was asked
for.

## Open

What a pen's drag should do. Read as a finger it pans, and one pen has no
second finger to tilt or turn with. The toolkit's touch does not say which
of the two it is.
