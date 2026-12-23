---
id: a-chamfered-outline-with-a-two-tenths-of-a-micron-line-is-refused-three-times-over
kind: issue
title: A rounded outline with 2e-7 m lines between its arcs spends the decision budget as a prism, and chamfered refuses BandGap and the pair budget behind that
status: open
opened: 2026-12-23
priority: P1
cost: H
refs: [a-budget-spent-before-the-walk-names-the-first-pair-not-the-one-that-spent-it]
---

## Finding

`sweep::all` `band_closed_mixed_chain_shapes::rounded_outlines_at_their_limits_chamfer_whole`
builds a plate whose outline has 2e-7 m straight lines between tangent
quarter arcs, and chamfers it. The body is valid: 2e-7 m is 20 bands at the
default ε. The at-rest gate refuses it, and each refusal hides the next.
Measured on `embedgate/merge-main-3`, `f64`, letting each refused body
finish.

1. **The prism, 10 faces: `Budget { Decisions }`.** No cell is split. Four
   part distances spend the bound, each a cap's quarter arc against the
   cylinder on the other side of a 2e-7 m line: 9.09M decisions each for
   `1v1`, 24.88M each for `2v1`. Every one of them answers clear, so this is
   cost. PR 10051 reads such an arc by the run of its feet; this body has
   not been run with it.
2. **The chamfered plate, 26 faces: `BandGap`** between the cone `19v1` and
   the plane `20v1`, the 2e-7 m wide face. The face's far ruling `11v1` is
   2e-7 m from the ruling `10v1` it shares with the cone, and the bracket
   stalls at (0, 2e-7).
3. **The same plate's walk, 65,536 pairs**, on cones either side of the 2e-7
   m face, `31v1`/`33v1` among them. Not traced further.

The test meets the same first two refusals at `Interval`.
