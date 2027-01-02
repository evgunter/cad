---
id: a-coarse-files-smooth-edge-refuses-at-rest-over-its-curvature
kind: issue
title: A sound file of seven or eight digits refuses at rest over how two faces curve at a smooth edge
status: open
opened: 2026-12-27
priority: P2
cost: M
---

Found by the review's draw for PR 11743 as that branch reads it: 8 of 90 files of
our own bodies cut to 7, 8 or 9 digits, with the last digit as their uncertainty,
refuse at rest at ε 1e-9:

> whether two faces meeting smoothly at an edge curve apart there is undecided.
> This curvature difference is within the file's declared coincidence distance
> ε_in = 1e-7 m, so the file cannot tell it from zero.

The bodies are lofts of plates with a rounded corner. The native body is read
clear at the run's ε. The file states two surfaces that meet smoothly, and whose
curvatures differ by less than its digits hold.

## Done when

It is known whether the gate needs that reading of an edge whose two faces are
one smooth surface to the file's precision; if it does, the refusal stands and
this row closes on that.
