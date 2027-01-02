---
id: a-shank-as-wide-as-the-crest-overlaps-the-thread
kind: issue
title: A shank, a sleeve or a die of the crest's own radius that reaches along the thread refuses
status: open
opened: 2026-12-27
priority: P1
cost: X
points: 20
---

With the crest a cylinder, a shank of its radius joins on the thread's end. A
cylinder of that radius that reaches along the thread still refuses:

- a shank that overlaps the last turn;
- a sleeve of the crest's radius about the thread;
- a bar of the crest's radius, cut by the thread or cutting it;
- a blank of the crest's radius less its die.

They are refused at the same two places, in this order, found by a trial that
opened the first (`newverbs/crest-trial`, `trial/logs`):

1. `PairRefusalSite::ScrewStand`, `ScrewMeets::Corner`: the flank ends on the
   other body's cylinder, at a corner of its section.
2. `EdgeCarrierUnsupported` at the site `GermFrame`: the helix edge lies in
   the other body's coincident cylinder, and how the two bodies stand to each
   other about it is read from a germ that knows no spline.

A crest that a cut turned down, which is a cylinder too, gets past the first
and is stopped at the second. Both are to be served together, since the first
alone only moves the refusal.

This is the riskiest step of the four that the trial found, as a wrong answer
at a shared edge keeps the wrong side.

## Done when

The four scenes above build at 20 turns, both hands, with the volume that the
closed form gives.
