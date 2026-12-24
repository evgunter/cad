---
id: an-honest-ring-a-hundred-eps-off-refuses-on-an-uneven-sheet
kind: issue
title: A ring a hundred eps from another loop refuses as in band on a spline sheet with uneven speeds
status: open
priority: P1
opened: 2026-12-24
---

## Seen (PR 10385's review, 2026-12-24; not re-run here)

A pocket 100 ε from the outline, or from another pocket, refuses
`RingContactEscalated` or `RingPairContactEscalated` on a degree-2 sheet with
an uneven net: control `x = -6, -4, 6` and `y = -6, 3, 6`, whose speeds vary
five times along each axis. All six such cases refuse at 100 ε and pass at
1000 ε. On bilinear, two-cell and skew sheets the same gaps pass at 100 ε.

The gap in metres is a lower bound from the wall's speed over a window
(`Meter`, `meter_about`, `crates/topo/src/spline_trim/loops.rs`), which is
loose where the speed varies across that window. The refusal then says "in
band" of a gap ten times past the band's end.

## Owed

A meter read about the near pair's own place rather than a wide window, or a
finer window tried before the refusal; and a refusal that says "not shown
apart" where the gap itself is not shown to be in the band.

- The sheet above at 100 ε, for a ring beside the outline and beside a ring.
