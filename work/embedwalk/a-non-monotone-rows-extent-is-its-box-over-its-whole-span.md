---
id: a-non-monotone-rows-extent-is-its-box-over-its-whole-span
kind: issue
title: clearance::row_of reads an axis a row turns back on by its chart box over the whole span, looser than the pieces between its turns
status: open
opened: 2026-12-05
priority: P3
cost: M
---


Found by EMBEDCHART's unit
`a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero`
(branch `embedchart/extent-sliver`), in its designers' reading. Unmeasured.

## Finding

`crates/topo/src/clearance.rs`, `row_of`: on an axis a row is not
monotone on (a harmonic `Free` channel with a harmonic term, a focal,
spiric, wall, projected or fitted image) the row enters the face's
extent by `Pcurve::chart_box` over its whole span `(t0, t1)`. That box
holds the row, so the extent is sound, but it is loose where the axis
turns back: the box of the whole span is wider than the hull of the
pieces between the turns, each read at its ends where it is monotone.
`injective::posed_extent` already reads a pose's rows in pieces
(`pieces_of`).

## What a fix needs

Read such an axis by the pieces between its turns (as `posed_extent`
does with `pieces_of`): each piece monotone on the axis contributes its
ends, so the extent is the hull of the row's true extremes and the
pieces' end enclosures. A loose extent costs a cell kept that the face
does not reach (a `Sheets` read that is not `Missed`), never a wrong
verdict; no witness is known to refuse on it.
