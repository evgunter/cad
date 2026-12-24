---
id: a-cones-leaning-cavity-walks-for-minutes-at-1e-6
kind: issue
title: A cone less a narrower one leaning 0.02 about their shared apex is refused for one plane-cone pair, and at ε 1e-6 the finish walks for minutes
status: open
opened: 2026-12-24
priority: P2
cost: E
---

## Finding

A 50° cone less a 20° one through the same apex, or a 45° less a 30°, the
narrower turned 0.02 about the apex (`sweep`'s
`a_leaning_cavity_that_shares_its_cones_apex_is_no_crossing`), on the gate
`2d1d2417a8`:

- **At ε 1e-9 and 1e-12 the finish refuses each**, `EmbeddingUncertified` at
  `Departure`: the base plane against the cavity's cone, at the section edge they
  share. The body itself is sound. The two cones touch at the apex alone, which
  is recorded and read as a tie.
- **At ε 1e-6 the row passes, but takes 477 s** for its four bodies (one core,
  opt-level 1) where the other two take about 2 s. Stopped twice in the
  first leaning body, the walk was presenting a plane's curved corner both times.
  Which verdict ends it there was not recorded.

## What is owed

The pair's shape, a section's row on one face and a corner the other face reads
at no angle, is what PR 10438 reads. Run the row again with it on the gate, at the
three ε, before anything else is tried. If the leaning bodies finish, the row's
refusal arm goes.
