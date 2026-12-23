---
id: clicking-in-a-mate-row-does-not-focus-it
kind: issue
title: a mate row is focused only by its 'mate N' radio, so it is unclear which row picks go to, and the focused row is not highlighted
status: closed
opened: 2026-12-18
priority: P1
cost: E
branch: ux/mate-rows
pr: 9792
closed: 2026-12-23
---


## Finding

Found by Ev mating a straight hollow tube to a hollow elbow in the viewer, in chat (2026-12-18). Ev: "clicking any button in a mate row should focus on that row,
instead of having a separate radio button, and the one that's focused
should be highlighted". Earlier the same evening Ev was "not sure it's
even editing mate 1, instead of the old plane mate mate 2 which is
struck out but not actually gone".

In the placement editor (`pane/create.rs`, the mate rows loop, about
line 1397) a row is focused only by `ui.radio(tool.active() == Some(at),
"mate N")` → `edited.focus(at)`. Choosing a kind, a sense, an offset or
striking the row leaves the focus where it was, so the next viewport
picks fill another row than the one just touched. Nothing but the small
radio marks which row takes picks.

## Fix

Any control in a row focuses it (the kind buttons, the sense radios,
the offset field, the pick rows), the "mate N" radio becomes a plain
label, and the focused row is drawn highlighted (a frame or a tinted
background), so it is plain where the next pick goes. A struck row is
never the focused one. UI only: no ratified text names the radio.
