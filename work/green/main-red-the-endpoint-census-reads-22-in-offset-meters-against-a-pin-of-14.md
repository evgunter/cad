---
id: main-red-the-endpoint-census-reads-22-in-offset-meters-against-a-pin-of-14
kind: issue
title: "Main red: the endpoint census reads 22 endpoint reads in geom-brep's offset_meters.rs against a pin of 14 (PR 9839)"
status: open
opened: 2026-12-23
priority: P2
cost: E
---

Found while merging main into `sectarms/trim-piece-degree-pad` (PR 9889),
whose diff does not touch the file.

`geom-core`'s
`certified_endpoint_census::every_production_endpoint_read_is_counted_and_dispositioned`
(`crates/geom-core/tests/certified_endpoint_census.rs`) reads
`crates/geom-brep/src/offset_meters.rs` at `(22, 14)`; the roster says
`(14, 14)`. Every other file agrees. The source and the roster entry are
both main's own at `721b9993d29`. The last merge to touch the source is
PR 9839 (`3fc3b1c3c3d`), and the roster's last change on main is PR 9779
(`afbf69f8704`).

The fix reads each of the eight reads for whether its bracket certifies,
and extends that file's note; the count alone is not the repair.
