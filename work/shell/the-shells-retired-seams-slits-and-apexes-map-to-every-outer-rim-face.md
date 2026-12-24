---
id: the-shells-retired-seams-slits-and-apexes-map-to-every-outer-rim-face
kind: issue
title: The shell's lineage maps a retired seam, slit or apex to every outer rim face
status: open
opened: 2026-10-12
priority: P2
cost: M
---

## What

`Shelled::lineage` (`crates/topo/src/shell.rs`) divides each seam,
slit and apex the chart reduction retired (`ShellNaming::dead`) into
every outer rim face of the body, its rest removed, because
`ShellNaming` does not say which chart a retired edge or vertex
belonged to. The census confirm still chooses among those faces, so a
record lands only where the touch is, but the lineage overstates the
images: a record on a dead seam of one chart is put to every other
chart's rim as well, and the division names no minted cell.

## Fix

Record the chart each retired edge and vertex belonged to in
`ShellNaming` (a row per retired cell naming its rim), and divide it
into that rim's faces alone. Row: a body with two designated charts, a
record on one chart's retired seam, asserting the lineage names that
chart's rim only.

Moved from `work/contacthold/` to `work/shell/` on 2026-11-25, when CONTACTHOLD closed (`docs/doc-ledger/contacthold-leaves-the-tracker.md`); id unchanged. The cleanup re-read the row against main at `6003877ad` and found it live.

## Merged from a-shells-dead-cells-name-every-outer-rim-as-their-pieces

The places a touch might be now are not the dead cell's pieces, so the
division states something false, though no carry goes wrong by it (a
landing still needs the census to confirm a touch).

What the narrowing needs: `RimNaming` holds `sources` (the chart's
designated faces) but not the seams and slits that its reduction killed,
and `ShellRetired` lists dead keys with no chart. The reduction knows the
chart when it kills the cell (the chart-merge step), so the row is a
`dead` list per `RimNaming`, or a `(dead cell, chart index)` row beside
`dead`. The dead cell's pieces are then that chart's `rims(rim)` alone.
Under (1a) (Ev on PR 7727) the opening stays unnamed, so a record on the
cell that lands on no rim of its chart refuses `Stale`.
