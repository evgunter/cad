---
id: a-rational-chart-whose-weight-falls-to-a-millionth-encloses-its-flux-thousands-wide
kind: issue
title: A trimmed rational chart whose weight falls to 1e-6 encloses its flux thousands wide, and wider each round
status: open
opened: 2026-12-23
priority: P3
cost: M
---

## What

The (2, 2) chart with weights `1 : 1e-6 : 1` along `u`, trimmed by a
descending or a near-the-top region
(`props::quad::trimmed::tests::the_rational_arm_holds_the_reference_across_charts_and_regions`,
`crates/geom-brep/src/props/quad/trimmed.rs`), reads a flux enclosure
that holds the reference and is thousands wide, so a caller that needs a
volume refuses on the width. The descending run has always read so
(4820 wide while a trim piece had to be shown monotone over its chord);
the near-the-top run was refused then.

## Measured (release, ε 1e-9, each round read alone)

Flux widths, against fluxes of 0.225 (descending) and 0.141 (near the
top):

| region | round 0 | 1 | 2 | 3 | 4 |
|---|---|---|---|---|---|
| descending | 4843 | 10322 | 16749 | 28982 | 67708 |
| near the top | 3412 | 7332 | 13241 | 26145 | 58171 |

The rule's remainder is 0.12 and 0.27 at round 0 and falls to 1.4e-5 and
2.7e-5 at round 4, so the width is not the outer rule's. It grows with the
number of pieces. The areas read `[-4700, 4701]` and `[-2920, 2921]`.

## Not established

Which term carries the width: the per-piece values where the weight is
near its least, or a pad.
