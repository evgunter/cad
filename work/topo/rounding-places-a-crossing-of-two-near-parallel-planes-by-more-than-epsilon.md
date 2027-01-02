---
id: rounding-places-a-crossing-of-two-near-parallel-planes-by-more-than-epsilon
kind: issue
title: Where two near-parallel planes cross and nothing else fixes the edge, rounding can place it by more than ε, and nothing says so
status: open
opened: 2026-12-26
priority: P3
cost: M
design: true
refs: [an-edge-between-near-parallel-records-stores-the-intersection-of-a-pair-whose-line-runs-elsewhere, 11426]
---


Found while weighing PR 11426 (2026-12-26). By arithmetic; nothing was run.

## What is wrong

Two planes whose slopes differ by 3e-10 cross in a definite line, fixed by the numbers that were written. But a height near 1 m is held to about 1e-16 m, and an error of that size moves the crossing by 1e-16 / 3e-10, about 4e-7 m. At ε = 1e-9 that is some 400ε. `[intrinsic.epsilon]` owes a place within ε of where it should be, so at `f64` the kernel cannot show that it keeps that here.

An edge that something written places (the side of a block that was cut away, a sketch's tangent joint) is not affected: its place is read from that, and not from the crossing.

## The question

- What does the kernel answer when a length is measured to such an edge, and when a claim is stated on it? The body and its volume are right either way.
- The designers of PR 11426 differ on a part of this. One would leave a claim undetermined wherever a change below ε in the written values could take it past its bound. The other would decide the claim, report the sensitivity (`docs/ERROR-DESIGN.md` E4), and call the answer unestablished only where rounding alone could change it.

P3, below the default for a gap that a design page discloses: nobody is known to have measured to such an edge.

**Closes when** a reading there either is within ε of the written place, or says that it is not established.
