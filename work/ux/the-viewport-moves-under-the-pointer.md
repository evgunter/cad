---
id: the-viewport-moves-under-the-pointer
kind: issue
title: the viewport jumps down when a status line appears or the toolbar wraps, so the next click lands somewhere else
status: closed
opened: 2026-12-10
priority: P1
cost: E
closed: 2026-12-11
pr: 8956
---

## Finding

Driven: the plate, `Reshape a body` → `Blend tool…`, then three
`vclick`s on three vertical edges read off the picture taken before
the first. The first click picked its edge; it also put the tool's
status line (`blend tool: …`) in a strip above the viewport, which
pushed the viewport down 27 points (`[viewport 0,23 …]` became
`0,50`), so the model moved and the next two clicks missed:
`blend tool: no edge under the cursor — no pick taken`.

The same happens when the toolbar wraps (two `Add … to the product`
buttons push `dark-neutral` to a second line, `s21.png`) and when a
failure's `failed: …` badge appears.

## Fix

The viewport's rect must not depend on how many lines the chrome has
this frame: reserve the status strip's height permanently, or draw the
tool's status inside the viewport (an overlay line) or in the tool's
own panel section, and keep the toolbar to one line (overflow menu).
A regression row: open a tool, pick, assert the viewport rect is
unchanged.
