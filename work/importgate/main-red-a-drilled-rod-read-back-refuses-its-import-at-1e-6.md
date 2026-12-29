---
id: main-red-a-drilled-rod-read-back-refuses-its-import-at-1e-6
kind: issue
title: Main red at 1e-6: three rows of a drilled rod read back refuse at the import
status: open
opened: 2026-12-27
priority: P1
---

All three rows of `crates/step-import/tests/a_drilled_rod_read_back_shells.rs`
fail on main at `CAD_TOLERANCE_EPS=1e-6` and pass at 1e-9. They fail at the
import (`:25`), before anything is shelled:

- `a_corner_nearer_the_far_side` (45 degrees, a hole of 0.0015, by 0.0025):
  "the length 9.999999997953053e-6 m (step_import::Reading::EdgeSection) lies
  in the band the file is read at".
- `a_tip_that_outruns_its_edges_middle` (25 degrees, 0.003, 0.0005): "whether
  the march of the section of an edge's surfaces has gone past the edge's own
  end is undecided", margin 6.79e-6.
- `an_end_between_the_loops_two_sides` (28 degrees, 0.0015, 0.0025): the same,
  margin -2.29e-6.

Run on 2026-12-26 on `origin/main` as fetched that evening, optimised, and on
the branch of PR 11709 with the same three refusals. They came with
683d1fd882c and a2be9cc4f8c (2026-12-26). The rows are in the slow set, which
the ε rows of `.github/workflows/ci.yml:623` leave out (`--profile ci`), so a
pull request's gate does not show them.

The two refusals are the ones that
`work/importgate/an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands.md`
describes. Either that is cured, or the rows stand down at 1e-6 and name it.

## 2026-12-29: one of the three is red at 1e-9 as well

`a_corner_nearer_the_far_side` passes at 1e-9 at 0395ab8a0e8 and refuses at
2db5e2c2fe7, the merge of PR 11224: edge #172, whether the march has gone past
the edge's own end is undecided, margin -8.84e-9. The other two rows still
pass at 1e-9.
