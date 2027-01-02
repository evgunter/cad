---
id: a-steep-cone-cut-in-a-hyperbola-prints-another-second-trip-since-pr-12075
kind: issue
title: A steep cone cut in a hyperbola prints another second round trip, since PR 12075
status: open
opened: 2026-12-30
priority: P2
cost: M
---


`crates/step-import/tests/bands_of_one_round_wall_come_back.rs`,
`a_wall_of_ours_cut_on_a_slant_round_trips`, has been red at every ε since
**SECTARMS PR 12075** ("a closed wall's seam crossed is joined", merge
`b5f93b04044`). It was bisected over main's first-parent merges between the 12-29
and 12-30 nightlies: the commit before it (`b43df9b5f53`) passes, and the merge
fails. Main `286141ec3fb` (2026-12-30) reads the same:

```
steep cone in a hyperbola: its second trip prints what its first did
```

The steep cone cut on a slant in a hyperbola goes to STEP and back once with its
cells, circles and volume as they were. The print of its second round trip then
differs from the first by more than the row's strays (1e-13). Which numbers move,
and by how much, is not read.

GREEN (lane C, round 17) pinned the row at every ε on that assertion.

## Done when

The second trip prints what the first did, within the row's strays, and the pin
comes off.
