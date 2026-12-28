---
id: r5-straddle-rows-miss-the-band-edge-they-name
kind: issue
title: The r5 straddle rows never reach the ε edge they name
status: open
opened: 2026-12-25
priority: P3
cost: E
---

`crates/topo/tests/review_m3_pr6.rs:652` says its deltas are "strictly
inside the band (default ε = 1e-12 per the gate's tolerance rows) and
exactly AT it", and `r5_straddle_f64` (`:655`) and `r5_straddle_interval`
(`:822`) both run `[0.0, 5e-13, 1e-12]`. No tolerance row has ε = 1e-12:

- the default is `1e-9` (`crates/geom-core/src/tolerance.rs`,
  `DEFAULT_EPS`), where every delta is under `ε / 900`;
- at `1e-6` they are smaller still against ε;
- at the least ε, `1.37e-12` (`.config/least-eps`), the largest delta is
  `0.73 ε`.

So no row puts the notch apex at ε, just under it, or in the open band
`(ε, K·ε)`. The section header (R5: "fixtures built to straddle the band")
and the interval row's doc ("the enclosure straddling the band edge must
surface as typed escalation or finding") claim exactly those poses. The
rows still pin that a touch decided within ε refuses; what they do not
exercise is the edge, which is where a reader comparing with `<` against
`<=`, or an enclosure crossing ε, would part company.

Fix: spell the deltas in the row's own ε, for example
`[0.0, 0.5, 0.99, 1.0].map(|k| k * Tol::witness().eps())`, and add one
delta inside `(ε, K·ε)`, with what the validator should answer there
stated. That needs a run at each tolerance row, since
`straddle_scenario` (`:598`) allows only four error classes and at the
edge another one may come out: if it does, whether it belongs in the
list is the judgement this row asks for.

Found by reading; no test was run.
