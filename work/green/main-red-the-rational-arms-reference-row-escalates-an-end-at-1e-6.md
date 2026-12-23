---
id: main-red-the-rational-arms-reference-row-escalates-an-end-at-1e-6
kind: issue
title: main red: the rational arm's reference row meets an untyped end escalated at eps 1e-6
status: closed
opened: 2026-12-14
closed: 2026-12-23
priority: P2
---

Found by `conic/poly-torus` (PR 9167) running the whole slow set at three ε for its review. The row is red on `origin/main` df8b29aa and on `origin/conic/polynomial` c49c08cc alike, and that PR's diff does not touch `props/quad`.

Command (from a checkout of main):

```
CAD_TOLERANCE_EPS=1e-6 cargo nextest run -p geom-brep -p topo --profile ci --ignore-default-filter \
  -E 'test(=props::quad::trimmed::tests::the_rational_arm_holds_the_reference_across_charts_and_regions)'
```

Panic, at `crates/geom-brep/src/props/quad/trimmed.rs:4721`:

```
(2,3) 1:6:0.2:4:1 / near the top: an untyped end Escalated { cause: Indeterminate { margin: MarginDiag(Value(5.386033488727133e-6, None, ZeroWord(0))), terminal_sliver: false, band: Band { zero: 1e-6, escalate: 9.999999999999999e-6 }, predicate: Some("props_trim_piece_monotone") }, check: Inventory }
```

At ε 1e-6, one end's reading (margin 5.4e-6, inside the ambiguity band `(1e-6, 1e-5)`) escalates, and the row meets it as an untyped end. It passed at the default ε in that PR's slow run. `work/quad/a-rational-charts-tangent-hull-refuses-monotone-pieces.md` names this row for another finding. The row takes about 240 s.

## Closed (2026-12-23, PR 9889)

`props_trim_piece_monotone`, the predicate that escalated, is retired, so
no end of the row's runs escalates. The row passes at ε 1e-6, 1e-9 and
1e-12.
