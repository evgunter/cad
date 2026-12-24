---
id: no-body-at-the-crossing-rims-spends-its-pair-budget-at-1e-6
kind: issue
title: Main red at 1e-6: no_body_at_the_crossing_rims spends its pair budget on A∪B at tilts (0, 0.3)
status: closed
opened: 2026-12-23
closed: 2026-12-24
priority: P2
cost: M
---

## Finding

`sweep::all sheets_part_on_slanted_rims::no_body_at_the_crossing_rims_is_told_it_crosses`
(slow set) fails at ε 1e-6, after about 200 s, on its first tilts:

```
tilts (0, 0.3) A∪B: Refused(Budget { stop: Pairs { max_cell_pairs: 65536 },
  a: FaceKey(5v1), b: FaceKey(8v7) })
```

The row pins a refusal at the crossing vertex instead. The message is the
same at `8de9f41200` (2026-12-23), at `42c3fb87ca`, just before PR 9903, and
at `f9dcf3cabe`, just before PR 10014, so neither caused it. Nothing earlier
was run. At the default ε the row passes (PR 10175's branch).

PR 10175, with which tier 3 keeps the side of two faces tangent at a vertex,
does not move it: on that branch the same tilts and operation spend the same
budget on the same two faces.

## Reproduce

```
CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- \
  --exact sheets_part_on_slanted_rims::no_body_at_the_crossing_rims_is_told_it_crosses
```

## Closed (2026-12-24)

The row passes on main `b9e57116db` at ε 1e-6, 1e-9 and 1e-12 (PR 10175's
comparison with main), and on that PR's branch. What moved it between
`8de9f41200` and there was not looked for.
