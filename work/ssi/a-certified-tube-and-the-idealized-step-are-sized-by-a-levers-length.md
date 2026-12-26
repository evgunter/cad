---
id: a-certified-tube-and-the-idealized-step-are-sized-by-a-levers-length
kind: issue
title: A certified tube's radius ladder and the idealized step are sized by a lever's length
status: dispatched
opened: 2026-11-23
priority: P1
cost: M
refs: [sizes-are-read-back-out-of-extent-levers, diameter-levers-of-a-datum-read-at-a-point]
branch: ssi/edge-reads-its-row
---


A lever read back as a length is a margin's business (`geom_core::Lever`'s doc: `Lever::length` is "the exit, not an entrance"). Three SSI quantities that size a region are read from `SsiDomain::extent`, the "lever arm of last resort", or from an edge's extent lever:

- **The certified tube's radius ladder.** `certify_branch` (`crates/geom-brep/src/ssi/certify.rs`) feeds the lever's upper end to `tube_ladder`, whose rung `k` is the radius `SSI_TUBE_RADIUS_MAX · extent / 2^k`. At rest the lever is the edge's own extent; in a search it is the domain's, a wall ball's diameter. So one carrier is offered two ladders.
- **The boundary pass's strips and corner cells** (`Pass::rungs` and the side reading in `crates/geom-brep/src/ssi/boundary.rs`): the same ladder, at the domain's extent, crossed into chart pads.
- **The idealized step**, `(SSI_IDEALIZED_STEP * ctx.extent) / speed` (`crates/geom-brep/src/ssi/march.rs`).

Every rung is proved, so nothing is unsound. What a wrong scale costs is work and answers: a ladder far wider than its branch probes rungs that cannot prove, and one under `64ε` is empty, so a short branch refuses.

**Corrected when it was read for its unit (2026-12-26).** The row said that the idealized step sizes a production march on the chart lane. It does not: the idealized stepper's one caller is `ssi::idealized_trace_r3`, the differential reference of the tests, and every production march is realized. The boundary pass was missing from the row.

**Wanted:** each scale read from what it sizes: the tube's from the carrier over its span, the boundary pass's from the wall's chart (a distance in space cannot tell a closed wall's closure from one lap), and the step's from the domain traced in. The lever stays for the margins.

The ONEROUND unit `reach-from-the-read-point` (`work/oneround/diameter-levers-of-a-datum-read-at-a-point.md`, closed) left the spline lanes' per-sample levers to `work/lever/spline-lanes-lever-their-per-sample-reads-at-the-spans-diameter.md`, which is about the same calls.
