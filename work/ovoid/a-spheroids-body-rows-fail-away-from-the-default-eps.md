---
id: a-spheroids-body-rows-fail-away-from-the-default-eps
kind: issue
title: The rows of a whole spheroid's body fail at eps 1e-6, and one at the least eps
status: open
opened: 2026-12-27
priority: P3
cost: E
---

`crates/sweep/tests/a_spheroids_body_measures_its_closed_form.rs`, run with
`CAD_TOLERANCE_EPS`, on main at `c6438114ee` and on PR 11774 alike:

| ε | Row | Refusal |
|---|---|---|
| 1e-6 | both | `ResolutionFinerThanEps`: `each_body` (line 93) asks for a resolution of 1e-9 whatever ε is |
| 1.37e-12 | `a_spheroids_body_is_enclosed_with_its_closed_form` | `Escalated` as `SphereFaceRead::LoopClosed`: a wedge at ratio 10, moved some 640 m, whose loop's gap is enclosed in `[0, 1.4e-12]` |

CI runs a file at the other two ε only where a diff touches it, so nothing is
red until one does.

**True when done.** The resolution follows ε, as in
`a_cut_spheroids_body_is_measured.rs`. The second is the rounding of a place
600 m out against the least ε, so the row asks for no more than its place
gives, or the body is nearer there. Both rows pass at the three ε.
