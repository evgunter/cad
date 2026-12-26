---
id: a-sheet-windows-read-over-a-box-astride-its-renames-mark-takes-one-copy-silently
kind: issue
title: A sheet window's read over a box astride half a turn from its centre answers one copy, leaves out members that read the other, and their records agree
status: open
opened: 2026-12-26
priority: P2
cost: M
---


**The site.** `crates/geom/src/azimuth.rs`, `read_in_as`: `Window::Sheet`
reads in the angle window and renames with `Period::near(read, 0)`, whose mark
at half a turn is decided outside the log (F31). `near` renames a whole box by
one count of turns, which it documents. A box astride `±π` (`x` negative, `y`
across zero) therefore reads one copy, `π` and past it, where its members with
`y` negative read `−π` and up. The cut side that is on the record is the angle
window's, at `−1`, and is alike for all of them. So nothing says that the box's
read is not theirs.

**Measured** (2026-12-26, the fix pass of PR 11465, a throwaway row): 1,152
small boxes on a grid about zero and clear of it, 81 members of each. At unit
size 324 of 93,231 members, in 12 boxes, read outside their box's answer, every
one with an equal record and in a box astride `±π`. At a size in band (`2e-10`
against `(1e-9, 1e-7)`), 621: beside those, a box astride angle `0` reads
`[0, τ]` whole from the turned formula, and its members below the axis are
renamed just under `0`. PR 11465's review found the same as 1,206 of 5,184.
Both were there before that PR, which changed only boxes that reach zero length.

**What it costs.** Modulo a turn every answer holds its members, and a caller
that renames the read about its own reference is served. One that reads the
angle against the sheet's window `[−v*, v*]` gets one end for a box that has
both. No document is known to reach it: the sheet's rename has a mark only at
the horn's cusp (`v* = π`), and a spindle's window stops short of it.

**Cure to weigh**: the rename's side on the record, as the cut side is, so that
such a box splits; or `Period::beside`, which answers the whole window there.
Either moves the cusp's own reading, narrow at `π` today
(`a_horns_cusp_and_its_neighbours_read_their_own_side_at_interval`).
