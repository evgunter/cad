---
id: a-cap-ten-zeros-off-a-node-aborts-at-the-join
kind: issue
title: a rod capped ten zeros (d = Kε) off a node: every Boolean of the one-cap poses ends BooleanError::Join on an in-band escalation, which stands Aborts
status: closed
opened: 2026-12-06
priority: P2
cost: M
closed: 2026-12-24
---


Filed 2026-12-06 by the EMBEDCORNER gate-standing lane, from the first review of PR 8269 (m4, `review/gate-standing.md` on `embedcorner/review-gate-standing-1`).

## Finding

`sweep`'s rim row (`crates/sweep/tests/bisector_nodes.rs`, `a_rim_near_a_node_answers_alike_in_either_operand_order`), poses *one cap* and *one cap past the station*: `B` capped `d` off (or past) the meeting point with `A`'s through rod, at `Tol::witness()`.

At `d = 10` zeros of the band (`d = Kε`), **all twelve cells** (six operations in both operand orders, both poses) end `BooleanError::Join`: "the operands' sections could not be joined: an Euler operation refused: the minted edge's description does not certify: the width the faces' angle is measured across at sample 1 escalated: margin 9.9999997e-9 lies inside the ambiguity band (1e-9, 1e-8)". `refusal()` is `Err(Aborts)`: an in-band reading at the join door stands as a kernel fault.

**Pre-existing on main**: run on `origin/main` at `ae1a3fad0b` (the row's offsets replaced by `10` zeros, every cell printed), with the same twelve `Join` refusals, each `Err(Aborts)`, and the same margins (9.999999717e-9 and 9.999999911e-9, one per operand order). R1 found no fault at k = 8, 9 and 11–14.

The row's offsets (…7, 15…) skip `k = 10`; its doc names this row as the offset it does not read.

## Fix

The join's Euler refusal over a minted edge's description stands as that description's own standing (an in-band width is row 1, ranked by its margin), not as a kernel fault; or the width the faces' angle is measured across is read at a sample the band decides. Then add `k = 10` to the row's offsets, and read the rim's vertex one zero off (excluded below).

## A second instance (2026-12-21)

The same row, pose *the rim's vertex* (`B` through), one zero off, on SPLICE's `one-owner-of-an-end` branch (PR 9688). There a joined root is its end's on the plane door. All six cells end `BooleanError::Join` on a minted chord's description: `Escalated { check: EndpointStart }`, predicate `carrier_endpoint_start`, margin about `1.0000002e-9` in the band `(1e-9, 1e-8)`, `refusal()` `Err(Aborts)`. On main (`29a9975d36`) those cells escalate `Crossing(OnEdge)` and stand `Margin`.

**The mechanism is two f64 readings of one distance straddling the band's edge** (measured by PR 9688's review, instrumenting `factored_crossing::plane_reads` at k = 0.8, 1.0, 1.2, 1.35 and 1.5). At k = 1: each end's carrier reads `0.707ζ` from each bisector plane (`Zero`); `cross` answers `Joined` with its run certified `On`; the end agreement (`curve_face::ends_agree`) agrees; the end's distance off the partner, its plane distance times the lever (`bool_factored_end_on_partner`), reads `0.99999997ζ` (`Zero`); the join then reads the same vertex-to-node distance as `1.00000016ζ` and escalates. No run certificate ran out and no reading sat in the band's gap: the two readings differ by about 2e-7 relative, ulp-scale on coordinates near 1. At k = 1.2 and 1.35 the same pose refuses typed in both operand orders (`VertexOnCurvedFace`, standing `Margin`); 21 asymmetric poses (the seam vertex offset in y and z, axes at 90°, 60° and 45°, three operations each) built or refused typed, none aborted. A sample, not a proof that the region is a knife edge.

A reader-level refusal would not catch it: the reader's `(pw − node).norm()` reads `Zero`. The cure is this row's (the join's Euler refusal standing as its description's own standing, `Margin`), or the join consuming the reader's decided margin rather than re-reading the distance. The row excludes the cell, as it does `k = 10`; read it again with this row's fix.

## Closed (2026-12-24)

By the first of the two cures: a carried chord's refusal in band stands by
its margin (`chord_join::carried_chord_refusal`), its two faces' angle or
the width that angle is measured across as `JoinError::SectionArcEscalated`,
an end off its vertex as `JoinError::Escalated`. The row reads both
offsets, and a hundredth to either side of each.
