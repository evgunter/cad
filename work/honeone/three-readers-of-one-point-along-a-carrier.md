---
id: three-readers-of-one-point-along-a-carrier
kind: issue
title: splitting/order.rs sorts a chain of sub-eps gaps by insertion order where the chain as a whole is in band
status: open
opened: 2026-10-15
priority: P3
cost: E
---

Found by PR 5188's review (style Q1 and Q4).

## Three readers of "these points are one point"

Three readers decide whether points are one point, each its own way:

| reader | reads | closes | in band | definitely apart within a chain |
|---|---|---|---|---|
| `crates/topo/src/boolean/carrier_cross.rs` `one_point_at_end` (5188) | 1-D metred gaps at a span end | one spread decision, `max − min` over the end's cluster | escalates `Crossing(Order)` | escalates |
| `crates/topo/src/boolean/vtxfac.rs` `ring_groups` | 3-D distances, `bool_contact_vertex` | union-find over pairwise Zero | escalates `VertexOnVertex` | joins transitively |
| `crates/topo/src/splitting/order.rs` `sort_along` / `group_coincident` | 1-D gaps along an edge | successive pairs only | escalates the comparison | the residual below |

They share a policy (no pair of one point in band) and nothing else. One helper cannot serve all three without moving outcomes: `ring_groups` partitions by union and must keep joining through a chain, while `one_point_at_end` identifies a cluster with its end, so a chain wider than the band contradicts it.

## The residual `order.rs` keeps

`splitting/order.rs:338-345` discloses the case the carrier cluster now escalates: a chain of sub-ε gaps whose successive gaps each read Zero, while their span lands in `(ε, K·ε)`. Those crossings sort in an order that can depend on insertion order, the same kind of operand-order choice 5188 closed in `carrier_cross.rs`.

Closing it, with one spread decision per run of Zero gaps that escalates in band, would turn the residual's builds into escalations. That needs its own fence.

## 2026-10-15 — `carrier_cross`'s reader is gone (FUSE, PR 5154)

The curve-pair reader (PR 5154) replaced `carrier_cross`'s candidate search with `geom_brep::curve_pair::meet`. `one_point_at_end` and `bool_carrier_cross_cluster_spread` (5188) go with it, so the table's `carrier_cross.rs` row no longer stands.
- A meeting at a span's end is now `Hit::End` on the span reading's raw chord, and the endpoint arms own it.
- The operand-order dependence 5188 closed is closed in the pose instead: two lines' tilt is levered by the overlap of their spans' projections, so a split does not move the verdict (`meet_rows::two_lines_read_whole_or_in_pieces_meet_alike`, and the glued-rod row building alike).

The other two readers in the table are untouched.

Moved from TWICE to HONEONE on 2026-11-20, by `git mv`, when TWICE merged into HONEONE: TWICE held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEONE carries.

## What remains (2026-12-24, tracker clean-up)

`carrier_cross`'s reader is gone. What is left to do is the residual that `crates/topo/src/splitting/order.rs` `sort_along` still discloses in its docs (`coincident_runs` replaced `group_coincident`): a chain of Zero gaps whose span is in band sorts in an order that is not a function of the positions alone. `vtxfac::ring_groups` joins through a chain on purpose and is not a defect.
