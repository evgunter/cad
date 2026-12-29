---
id: a-turned-loft-written-to-step-refuses-on-reading-back
kind: issue
title: A loft turned off the axes, written to STEP and read back, refuses in half its poses at the default tolerance
status: open
opened: 2026-12-26
priority: P2
cost: M
---


Found by ONEROUND's `stored-direction` unit while checking that a direction
survives a round trip.

The fixture `loft_prism`, imported, turned as a rigid body, finished, written
by `step_export::step_string` and read by `step_import::import_step`, all at
`ε = 1e-9`. Twelve poses, `k = 0..12`: a turn by `0.3 + 0.2·k` about
`(sin 1.3k, cos 0.7k, 0.3 + |sin 2.1k|)`. Poses 1, 2, 3, 4, 6 and 7 refuse:

> entity #54: the file's statements miss each other by at least
> 1.1641523e-9 m (step_import::Reading::EdgeOnDescription), in the band it is
> read at (its declared coincidence distance ε_in = 1e-9 m)

- The miss agrees to seven digits in all six, so it is the body's own and not a
  rounding of the pose. It stands just past `ε`, in the gap, and which side
  answers turns on the pose.
- The kernel's own export of a body it holds as finished does not read back at
  the tolerance it declares.
- `main` at `699af135ba` and `oneround/stored-direction` refuse the same six
  poses on the same bytes.
- Fourteen other fixtures of `SOLID_FIXTURES` read back in all twelve poses.
  `lily_lantern`, `composed_die` and `die_pips` were not run.

Not traced: which edge #54 is (a straight seam of the loft is the guess), and
why the poses that read back do.
