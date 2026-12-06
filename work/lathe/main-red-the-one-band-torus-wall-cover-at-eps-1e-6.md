---
id: main-red-the-one-band-torus-wall-cover-at-eps-1e-6
kind: issue
title: main red: a_one_band_torus_wall_covers_its_band at eps 1e-6, its cover's top 0.5 + π·1e-6 against a slack of 1e-6
status: open
opened: 2026-12-06
priority: P2
cost: E
---

## What is red

`sweep::all a_one_band_face_covers_its_face::a_one_band_torus_wall_covers_its_band`
(`crates/sweep/tests/a_one_band_face_covers_its_face.rs`, the torus row) at
`CAD_TOLERANCE_EPS=1e-6`:

    torus band's cover y ∈ [-0.00000000000000011102230246251568, 0.5000031415926537], the band's own [0, 0.5]

The row's `SLACK` is the constant `1e-6`; the cover's top is over the band
by `3.14159…e-6`, π·ε. At the default ε the row passes.

## Where it was seen

- Probe 47715629651 on `main` at `ea6a75fa05` (2026-12-06), package
  `sweep`, filter `a_one_band_face_covers_its_face`, eps 1e-6: red, the
  other three rows of the file pass.
- PR 8169's `test (kernel)` (run 47712314219), whose eps sweep runs
  `all()` because the PR touches `geom-core`; main's own runs read
  green because their eps sweep did not select the row.
- The PR's head alone (probe 47715637931, before merging this main)
  passes it, so it came in with main, most likely with the row's own
  last change (`7946a4057f`, "a sphere face's cover reads its side
  with the tips it holds"); not bisected.

## The question

Whether the cover's π·ε pad is the cover's to carry (then the row's slack
should scale with ε) or the cover is over-wide at a coarse ε.
