---
id: the-edge-certificate-reads-no-crossing-on-a-smooth-row-the-guard-clears
kind: issue
title: On a smooth row that two spline walls share, the edge's certificate can read no crossing where the boolean's guard clears the pair
status: open
opened: 2026-12-24
priority: P2
cost: M
---


The edge certificate asks that the two stored walls of a shared spline row cross along the whole of it (`ssi::row_crossing`, called in `crates/geom-brep/src/certify.rs`). Where the walls run on smoothly through the row, no crossing margin has a sign, so the row refuses.

The boolean's interior-loop guard reads the same row through the same walk (`row_cover` in `crates/geom-brep/src/ssi/four.rs`) with one reading more: a piece with no sign is read where the walls leave the row to opposite sides of a plane (`crates/geom-brep/src/ssi/apart.rs`). `row_crossing` passes `|_| false` in its place.

So a union can pass the guard and then stop where its rim is described. The cost is a refusal and no wrong body.

The apart reading can't simply be handed to the certificate. It shows that the walls meet nowhere else beside the row, and the certificate also needs the row's class: a touch along all of it.
