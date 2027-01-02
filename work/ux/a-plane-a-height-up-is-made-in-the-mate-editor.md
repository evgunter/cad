---
id: a-plane-a-height-up-is-made-in-the-mate-editor
kind: issue
title: New plane opens the mate editor (plane, axis, point, direction, flag, pivot, frame; opposed, flush) to make a plane 30 mm up, and the slide that does it sits below an incomplete mate
status: open
opened: 2026-12-27
priority: P3
cost: M
design: true
---


Found by the daily UX drive of 2026-12-27 (a funnel: a 5 mm circle at the base lofted to a 20 mm circle above it), driven at 1400 × 900 with `crates/viewer/examples/drive.rs` on main `0f3f16624b`. Every script starts `window 1400 900`, `click "Add"`, `click "New profile"`, `click "m"`, `click "mm"`, `click "Add circle loop"`.

## Finding

`click "Add"`, `click "New plane"` opens the placement editor on a new
datum: "Place: editing the datum Datum 1. Picks fill mate 1: what it
meets, each a face, or a datum", a row of seven mate kinds (`plane`,
`axis`, `point`, `direction`, `flag`, `pivot`, `frame`), **remove**,
**opposed**, **flush**, an offset, `on: the datum's xy plane`,
`to: plane: pick a flat face` and "incomplete: not part of the placement
yet", then **add a mate**, then six slide and spin rows, then **Close**.
With only a profile in the document there is no flat face to pick.

What a person wants here, a plane 30 mm above the base, is the fourth of
the six rows at the bottom (`slide along z`), under a mate that the
editor itself calls incomplete. It works (Close, and the datum reads
`slide along z value = 30 mm`), but nothing on the form says so, and the
words are an assembly's. The related open row
`a-plane-at-an-angle-to-a-face-has-no-visible-way` is the angled case.

Design: whether New plane opens on the common cases (parallel to a plane
at a distance, through three points, at an angle about an edge) with the
mate editor behind them.

Filed by the daily UX drive.
