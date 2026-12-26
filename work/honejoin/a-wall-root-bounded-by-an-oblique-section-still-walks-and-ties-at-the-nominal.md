---
id: a-wall-root-bounded-by-an-oblique-section-still-walks-and-ties-at-the-nominal
kind: issue
title: A wall root bounded by an oblique section still walks its region and ties at the nominal
status: open
opened: 2026-10-27
priority: P2
cost: H
design: true
---

`revalue_corpus::reader_ties_at_the_nominal` reads 22 exact ties in
`cut_cylinder`, all `bool_ruled_region_roots_coaxial`, after the side
reader's turn readings landed. They come from the wall's region walk
(`crates/topo/src/ruled_region.rs`, a parallel leg against a
rim, coaxial by construction) at the wall's roots, on rays aimed at
planar faces.

`solid_contain.rs` `wall_crosses_by_turn` holds a cylinder root by the
turn of its loops on an annulus image of the wall. That image carries a
ruling to a radial segment and a parallel to a circle, so `loop_turn`
reads both exactly. `cut_cylinder`'s walls are bounded by the tilted
cut, an ellipse. Its image is no circle and no segment, so
`loop_turn` returns `None` for them, and the root falls back to the
walk.

**The design question** (two readings, neither built):

1. **Split the section at the root's azimuth**, and read each piece by
   chords inside a sector of under half a turn about the axis. Such a
   chord's turn about the root's image equals the piece's turn, since
   the sector is convex and excludes the root's ray. This asks where
   the root's azimuth lies against each piece's span, which ties where
   the root sits on a piece's end azimuth. The turn is continuous
   there, but the question is posed.
2. **Another image of the wall** in which a plane section is a circle
   (or a line), so that `arc_turn`'s cross-ratio form reads it without
   asking. None is known to the row's author; the annulus map was
   chosen for rulings and parallels.

Measured: 22 ties, all in `cut_cylinder`, at ε 1e-9.

Moved from SIDETIES to HONEJOIN on 2026-11-20, by `git mv`, when SIDETIES merged into HONEJOIN: SIDETIES held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one HONEJOIN carries.

## Read 2026-12-26 (nothing run)

Still so: `loop_turn` (`crates/topo/src/solid_contain.rs`) returns `None` on
any carrier but a line or a circle, which sends the root to the region walk.
A third reading, derived by hand here and not built or checked by a run. An
oblique section is a graph over the azimuth, so the root `p` is above or
below it, at `p`'s own azimuth, by the sign of `p`'s signed distance to the
section's plane over `n·axis`. A piece of the section from `a` to `b` can
then slide along the rulings to a parallel on that same side of `p`, without
crossing `p`. Its turn about `p` is the sum of three that `loop_turn`
already reads: the ruling at `a`, the parallel's arc, the ruling back to `b`.
- It does not ask where `p`'s azimuth lies against the piece's ends. A ruling
  slid along could meet `p` only at `p`'s own azimuth, where the end is
  already on the parallel's side of `p`.
- What it asks is `p` against the section's plane, zero only where `p` is on
  the section's own carrier. That can happen off the piece, on the ellipse's
  unused stretch, where the side is then a tie.
- It needs the section's plane and `n·axis` clear of zero, and the edge's
  distance off its true section covered as the ruling and parallel are now.
