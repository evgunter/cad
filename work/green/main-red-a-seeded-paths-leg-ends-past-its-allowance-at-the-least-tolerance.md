---
id: main-red-a-seeded-paths-leg-ends-past-its-allowance-at-the-least-tolerance
kind: issue
title: main red: with one seed, a path's leg ends farther from its target than its allowance at the least tolerance
status: open
opened: 2026-12-27
---

Filed by NEWVERBS. `profile::all`
`open_path::a_paths_courses_run_end_to_end` (`crates/profile/tests/open_path.rs:717`)
fails with

```
CAD_FUZZ_SEED=0x10276936583df089 CAD_TOLERANCE_EPS=1.37e-12
```

on main with PR 11899 in it (2026-12-27) and on PR 10225's branch alike: leg 3 does not
"end where it is drawn to". Other seeds pass at that tolerance, so a gate meets
it by chance.

The row's bound is `allowed + eps + 1e-13`, where `allowed` holds the slack of
the leg's departure over its length. By how much the end is off was not read,
nor whether the bound or the course is at fault.
