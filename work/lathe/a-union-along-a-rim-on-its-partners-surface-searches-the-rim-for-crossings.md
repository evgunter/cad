---
id: a-union-along-a-rim-on-its-partners-surface-searches-the-rim-for-crossings
kind: issue
title: A union of a loft with the cylinder it stands on takes 12 s, searching the shared rim for separate crossings
status: open
opened: 2026-12-25
priority: P2
cost: M
---


A round loft on the cylinder whose rim it starts from: two bodies of a few
faces each, joined in 12 s in a release build. In a test build it is 150 s.

| Pose (radius 1, height 1, lean 0.3) | Main `479652a58` | One wall an arc |
|---|---|---|
| circles start at 0° or 90° | 11.7 s | 15 s |
| start at 45° | refused after 5.6 s | 15 s |

One run each, on a machine doing other work. Where the walls keep one sign
along the rim the union takes 0.7 to 9 s.

**Where it goes.** Nine stacks sampled over one run all stand in one place:
the section of the loft's wall with the cylinder (`pair_section`), its
boundary pass (`geom_brep::ssi::boundary`), reading where the wall's four
sides cross the cylinder (`ssi::section::implicit_roots`). One side is the
shared rim, which lies on the cylinder. The implicit form along it is zero
to a rounding, so no piece of it is ever clear of a root, and the search
halves the whole side to its last level.

**The likely cure** is to ask first whether a side lies on the partner: the
form along the side is one polynomial, and its coefficients decide at once
that it is zero within the band. The rim's own certificate reads the same
thing. Not tried.
