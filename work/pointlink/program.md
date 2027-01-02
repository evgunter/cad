---
id: pointlink
kind: program
title: POINTLINK — what a solid holds at a point is one link, with no direction that the kernel drew in it
status: active
opened: 2026-12-28
group: kernel/boolean/contact
prefix: pointlink/
tag: (POINTLINK orchestrator)
paths: [crates/topo/src/link/*, crates/topo/src/star/*, crates/topo/src/boolean/sectors.rs, crates/topo/src/boolean/vtxfac.rs, crates/topo/src/boolean/pinch.rs]
keep_out: [opened 2026-12-28 (Ev, in chat) by splitting BOXFINISH per work/README.md Track size - it held 300 open rows at 192 points against 30 - every row moved by git mv with its id and body unchanged - BOXFINISH keeps only what its lanes had already begun and lands it - its open pull requests still edit some of these rows and a merge of main carries the edit over the move - ground is shared with BOXFINISH and its other successors POINTLINK SELFTOUCH NEARCOPY LEAFRECORD BOXWIDTH]
---

**A solid at a point is its material, faces and edges as regions, arcs and
nodes of the directions there, held once for the point.** The design is
decided (PR 11819, `docs/DESIGN.md` `[one-way.places]`): a face's part is
arcs between real edges, no arc is cut by a direction that the kernel
draws, and two arcs meet by a table on the real ends' sides. The link and
its table are on main. This track carries them to the readers that still
cut a corner: the Boolean's pierce, vertex against vertex, the fuse of two
vertices at one point, the check at rest, and the answer on the record.

Slate: `work/pointlink/plan.md`; narrative in `work/pointlink/log.md`.
