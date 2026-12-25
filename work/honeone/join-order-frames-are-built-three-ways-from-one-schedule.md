---
id: join-order-frames-are-built-three-ways-from-one-schedule
kind: issue
title: The in-plane frame from SCHEDULE is built in containment's ray parity, and the table walked another way in solid_contain and sphere_region
status: open
opened: 2026-10-10
priority: P3
cost: E
---


Found by PR 4224's review (CLEAVE, the join order's frame), not merged
there: one rule per home.

The rule "project a `SCHEDULE` member into a plane of unit normal `n`,
gate its in-plane fraction levered by a length, normalize it to `u`,
and take `v = n × u`" is written once and the table read another way:

- `splitting::containment`'s in-plane ray parity (the closure handed
  to `ray_walk::walk` in the loop walk: `d_raw = r − n(n·r)`,
  `Margin::levered(|d_raw|/|r|, extent)` under the caller's arm row,
  then `d_raw.normalize()` and `normal.cross(d)`);
- `solid_contain`'s closest-hit sweep walks the same table as
  raw space directions (`r.map(T::from_f64).normalize()`), and
  `sphere_region` maps the table again.

A second projecting copy, the split's join order (`in_plane_frame`), went
with that order: the split orders no crossings of different faces.
