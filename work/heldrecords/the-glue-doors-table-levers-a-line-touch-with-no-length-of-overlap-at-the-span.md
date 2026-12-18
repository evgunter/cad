---
id: the-glue-doors-table-levers-a-line-touch-with-no-length-of-overlap-at-the-span
kind: issue
title: The glue door's table levers a line touch whose faces' extents meet in no length at the line's span, not at a shared run
status: open
opened: 2026-12-16
---

Found by the delta review of PR 9314 (style item, `boolean/mod.rs`, the
glue door's line arm in `verify_distinct`, "Where they do not").

The glue door reads its C4 table over the two faces' meet whenever the
faces' extents along a tangent line meet along a length. In that case the
second order is levered at the faces' shared run off the line
(`geom_brep::shared_run()`). Where the extents meet in no length, the door
records no touch along the line (`locus_through_both_faces`). The table
still runs, though, over `line.span` with no reach (`table_extent(…,
None)`), so its second order is levered at the span's own extent along the
line. That is a length along the locus, where the carriers do not part,
not a run off it.

Nothing that arm decides is recorded. Its verdict still gates the door:
an in-band second order refuses the pair, and a definite one lets the
door go on to its junction and rim readings. So a pair whose span is long
and whose faces barely run off the line can be read definite here.

Not measured: no witness has been built where the span's arm and a shared
run would read the pair differently.

Owed:
- read the shared run here too, or say why a pair with no length of
  overlap needs no second order at all;
- build the witness and pin it.
