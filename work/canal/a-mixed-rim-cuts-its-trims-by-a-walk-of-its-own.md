---
id: a-mixed-rim-cuts-its-trims-by-a-walk-of-its-own
kind: issue
title: The mixed rim cuts its trims by a walk of its own beside the closed run's
status: open
opened: 2026-12-28
priority: P4
cost: E
---

`rim_phase_mixed` (`crates/sweep/src/blend/surgery.rs`) cuts each host trim
by a walk of its own: `flank`, the check that both ends are feet, and the
`mef`. `cycle::trim` (`crates/sweep/src/blend/cycle.rs`) is the same moves.
What differs is where the trim's spec comes from: a closed run states it
beforehand, and a mixed rim draws it between the feet as the body holds
them, link by link. The mate trims are picked by `trim_chords`, which
`flank` would serve as well.

## Done when

One function cuts a trim between two feet for both, given how to draw it.
