---
id: main-red-cert5-offgrid-rational-volume-pads-over-their-ceiling
kind: issue
title: main red (slow set): cert5_offgrid_knot_rational's blade-6 and blade-10 volume pads read over their 4.096e-6 ceiling
status: closed
opened: 2026-12-02
priority: P1
cost: E
closed: 2026-12-02
pr: 8086
---


## The finding

Found by the STRUT reversal lane (PR 7918) while separating main's reds
from the branch's. Reproduced on a clean `origin/main` at `985009a7b7`,
debug build, default ambient ε:

```
cargo nextest run -p sweep -E 'test(/cert5_offgrid_knot_rational/)'
```

Both rows panic at `crates/sweep/tests/cert5_offgrid_knot_rational.rs:323`,
the pad ceiling pinned beside each certificate:

- `six_stations_with_offgrid_knots_certify`:
  `PAD CEILING blade-6 (deg 2): volume pad 0.000009738189284661896 vs 0.000004096`
- `a_cubic_skin_with_six_offgrid_knots_certifies`:
  `PAD CEILING blade-10 (deg 3): volume pad 0.000004426449727201744 vs 0.000004096`

PR 7918's merged tree reads the same two numbers to the last digit, so the
reversal does not move them. Both rows are in the slow set, which hosted CI
runs on a PR only when the diff touches them, so main's own runs do not show
the red.

## What a fix is

Bisect main for the change that widened the pads (the file was last
edited on main at `b20f9e6e11`, 2026-11-25). If the
wider enclosure is the right reading, re-pin and say what moved; if not,
fix the enclosure.

## Closed (GREEN, lane `green-p1-batch-a`, PR 8086)

Held: `test_utils::pinned_red::row` at ε = 1e-9 around both rows in
`crates/sweep/tests/cert5_offgrid_knot_rational.rs`, pinned to main's pads
(blade-6 `0.000009738189284661896`, blade-10 `0.000004426449727201744`,
each against `0.000004096`). At 1e-6 both pass (nightly run 46817639255).
Below the default ε the ceiling is not read.

The cause is not bisected. Filed on QUAD, with the grazing-plane split's
pad, as
`work/quad/two-volume-pads-pass-their-ceilings-at-the-default-eps` (P1).

## Resolved (2026-12-15, `quad/pad-ceilings`)

Bisected to PR 7884 (`93f574113e`), which reads the resolution over
the whole surface: its first parent passes with a pad of 1.107e-6, and
7884 reads the pads above to the last digit. The pads are honest
against the extrusion oracle at every resolution down to `ε`. The
ceiling asked less than `pinned_resolution` promises (`len·A/2`,
1.31e-5 here), so the row was out of contract. It now asks its window
as a `Settle::Contains` of the oracle, and the pins are out
(`work/quad/two-volume-pads-pass-their-ceilings-at-the-default-eps`).
