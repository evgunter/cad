---
id: a-mass-propertys-repr-prints-the-middle-of-its-enclosure-alone
kind: issue
title: MassProperties prints the middle of its enclosures and not their widths
status: closed
opened: 2026-12-24
priority: P2
cost: E
branch: pydoor/missing-required
closed: 2026-12-26
pr: 11406
---


Found by the review of PR 10431 (LATHE). It is main's.

`MassProperties.__repr__` (`crates/pncad-py/src/py/value.rs:550`) prints
`volume` and `surface_area`, the middles of two enclosures, and leaves out
`volume_pad` and `area_pad`. `[tolerance.measure]`: a certified measurement is
an enclosure, never a number alone, and its width is part of the value. On an
early head of that PR a body of 6.35 m² printed as 41.5 m², where the
enclosure was 41.5 ± 35.5 and held the truth.

## Done when

The repr shows each number with its half-width.

## Closed

2026-12-26, PR 11406: the repr shows both numbers with their half-widths. No other repr of the binding leaves one out.
