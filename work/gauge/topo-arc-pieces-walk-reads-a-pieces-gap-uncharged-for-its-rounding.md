---
id: topo-arc-pieces-walk-reads-a-pieces-gap-uncharged-for-its-rounding
kind: issue
title: topo's ArcPieces walk clears a piece on its gap uncharged for the carrier point's rounding (PieceRead::rounding)
status: open
opened: 2026-12-13
---


Filed by CONIC's `conic/far-touch` lane, from its sweep. The ground is `crates/topo/src/splitting/*`, which is shared; it goes on GAUGE's slate because GAUGE's plan names that shared ground. Move it if another owner fits better.

## Finding

`ArcPieces::walk` (`crates/topo/src/splitting/containment.rs`) settles a piece on `clear(p.gap - p.reach)` and stops on `!clear(p.gap)`. In both, `p.gap` is the distance to the carrier's point at the piece's middle as evaluated (`Curve3::point_walk`), and that point rounds at the carrier's own digits. On a conic held far from the origin the rounding is about 7·u·far (centre-held) to 19·u·far (arc-held). `Curve3::point_walk` now carries a bound on it in `PieceRead::rounding` (CONIC, `conic/far-touch`), and `geom`'s own walk charges it. This walk does not. Not measured.

## Settles when

The walk's two readings charge `p.rounding` (the settle on `p.gap - p.reach - p.rounding`; the stop on a gap moved toward zero by it), or a stated argument shows that the caller's lever already exceeds it.
