---
id: the-half-angle-walk-cuts-its-pieces-at-shares-that-widen-over-an-enclosure
kind: issue
title: The half-angle walk cuts its pieces at shares formed in the scalar, so over an enclosure its pieces' ends widen at every cut
status: open
opened: 2026-12-26
priority: P3
cost: M
---

**What is so, by reading.** `geom_brep::half_angle::certified_subdivision` cuts a piece at `l + (r - l)·k`, formed at the scalar
(`cut_piece`). Over an enclosure each end's width grows at each cut by the widths of both, as the walk past a shared end's did
(`a-search-past-a-shared-end-cuts-one-piece-thousands-of-times-over-a-box`).

**What it does not do**: run on. Before each cut it asks whether the piece's length is definite, and it stops on `Unsettled::Tangency` where
that is not shown, as it is not once the two ends overlap.

**What it may cost, not measured**: a refusal where a piece could still be cut. From ends a rounding wide, some twenty-five cuts would
bring the ends' widths up to the piece's length, near 1e-8 of the arc, which is the size of the band at ε 1e-9.

**A cure at hand**: `geom_brep::shares::Shares` holds a piece as two numbers and hands out no cut without its floor. This walk also
hands its roots on at the scalar, so what a root's ends are then has to be said.

**Done** when a pose is known that it refuses for this, and the walk answers it; or when the walk is shown to lose none.
