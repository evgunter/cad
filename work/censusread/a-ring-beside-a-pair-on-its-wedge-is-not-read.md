---
id: a-ring-beside-a-pair-on-its-wedge-is-not-read
kind: issue
title: A thorn beside a sliver, or a needle beside a void, on the pair's own wedge refuses in band
status: open
opened: 2026-12-25
priority: P3
cost: M
---

Found by CENSUSREAD's `thorn-in-the-gap` lane, 2026-12-25. Priority P3: a
refusal and not a wrong verdict, and no body that the kernel builds is known
to reach it.

## What

`rest::ring_in_a_gap` (`crates/topo/src/link.rs`) reads a ring of horns along a
ray of a pair's closed wedge only where the ring could stand in the pair's gap:
a thorn at a void, a needle at a sliver. The other two, a thorn at a sliver and
a needle at a void, would have to stand *beside* the pair, above or below both
sheets. They answer `Unread(InBand)`, touching or crossing alike, as they did
before that reading was built.

A thorn along one ray with a sliver, clear of it, is a touch. One that meets
the sliver is a crossing.

## The fix

The cut is the same as in "A ring in a gap" (`crates/topo/src/link/README.md`),
but the region is not convex: it is what is past one sheet *or* past the other.
Every corner decidedly past one same sheet proves a rest. Corners on both sides
do not decide it alone, since an edge of the ring may still run through the
pair, so a crossing needs a corner decidedly within the pair.
