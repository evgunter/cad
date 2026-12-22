---
id: a-smooth-shared-row-is-not-read-at-a-dual-or-symbolic-scalar
kind: issue
title: A smooth shared row is not read at a dual or symbolic scalar, so a loft states its smooth junctions on one wall there
status: closed
opened: 2026-12-20
priority: P1
cost: M
closed: 2026-12-21
pr: 9677
branch: embedsmooth/loft-shared-row
---


Filed by the loft-shared-row lane (2026-12-20).

**The gap.** The contact reader's net identity reads a shared row as one net only where `Posed::same_row` (`crates/geom-brep/src/contact.rs`) holds. That check compares the two charts' knots and row with `Real::same_value`. `same_value` is `false` at a dual (`Real`'s default), at `Sym` and at the recording scalar. At those scalars a shared row's certificate always falls to the crease reading (`ssi::row_crossing`, from the shared-row arm of `run_checks` in `crates/geom-brep/src/certify.rs`). That reading proves a crease crossing, but it cannot read a smooth junction, where the walls touch along the row. It returns `Unread`, and the certificate escalates with `shared_row_crossing`.

**Where it bites.** The loft offers each wall–wall junction the nets hold value for value as a shared row (`one_row` in `crates/sweep/src/loft.rs`). Where the certificate refuses, `state_junction` states the junction as its image on one wall. At `f64` and `Interval` a smooth junction is stated as a shared row. At a dual or `Sym` the same junction is stated on one wall. The copy-out differential (`review_copy_out_differential`) therefore sees different descriptions for a loft with a smooth junction across those scalars. No fixture in its set has one today: its lofts' junctions are creases.

**What would close it.** A net identity that holds at every scalar. One way is to compare the value channel, as `one_row` does with `SpanLocate::structure_bracket`, because the builder shares the row's control points bit for bit. Another is to read a smooth junction without the identity. The derivation records at `Sym` and at the recording scalar are why `same_value` answers `false` there, so whichever reading is chosen must keep them.

**This departed from DUAL-DESIGN DL3.** A dual build's copied-out base must be the base build. A loft whose junction is smooth stated it as a shared row at `f64` and on one wall at a dual, so the two copies differed in that edge's description.

## Closed

Closed in the same PR that opened the gap (9677). The net identity now reads its premise on the value channel. `Posed::same_row` compares each knot, weight and control point with `SpanLocate::same_structure`, in place of `Real::same_value`. `same_structure` holds where both structure brackets are one point and the same real, so an enclosure wider than a point is never read as one value. The contact class is still derived at the build's scalar, and its decisions are made on the value channel. So a dual or symbolic build reads a smooth junction as touching, as its base does, and the loft states it as the same shared row.

The loft's own gate (`one_row` in `crates/sweep/src/loft.rs`) reads with the same predicate. Every junction held on one wall is recorded with its reason (`Lofted::one_wall_junctions`). `a_smooth_junction_loft_copies_out_at_dual64` (`crates/sweep/tests/review_copy_out_differential.rs`) pins the result: a circle of arcs lofts with four shared rows and nothing held at `Dual64` and at `f64`, and the dual body copies out to the plain build's.

At `Interval` the class is certified, and a row held in enclosures wider than a point reads no identity, so such a junction, or one whose contact escalates there, can still be held on one wall. That case is the enclosure side of the loft's scalar posture, not DL3's.
