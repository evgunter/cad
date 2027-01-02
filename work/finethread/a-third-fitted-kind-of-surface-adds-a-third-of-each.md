---
id: a-third-fitted-kind-of-surface-adds-a-third-of-each
kind: issue
title: A third fitted kind of surface would add a third certificate slot, a third read and a third validator arm
status: open
opened: 2026-12-26
priority: P3
cost: M
---

An approximating surface is a description, a fit and a certificate, and
there are two kinds: an offset and a screw's wall. `geom` holds the two as
one type (`SurfaceDescription`). `topo` holds each by itself:

- the slot's certificate (`HeldOffset`, `HeldScrew`) and what a reader is
  given (`ApproxRead`, `ScrewWallRead`), in `crates/topo/src/geometry.rs`;
- the door that certifies one (`SurfaceSlot::certify`,
  `SurfaceSlot::certify_screw`) and the lane behind it;
- the two arms of `crates/topo/src/validate.rs` that prove a stored
  certificate again, each with its own errors
  (`ValidationError::ScrewCertification` beside the offset's).

They were left as two because their certificates share no number: an
offset's is a distance over cells with a fold's margin, a screw's is a hull
over one span and one section. A third fitted kind (a pipe about a curve, a
variable blend) would add a third of each.

## Done when

One held certificate, one read and one validator arm serve both kinds, with
what differs behind the description's own type, or the row says why two are
right.
