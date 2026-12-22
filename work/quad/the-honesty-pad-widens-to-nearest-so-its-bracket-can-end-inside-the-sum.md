---
id: the-honesty-pad-widens-to-nearest-so-its-bracket-can-end-inside-the-sum
kind: issue
title: quad/net.rs widen adds its pad rounding to nearest, so the widened bracket can end inside the real sum
status: open
opened: 2026-12-21
priority: P3
cost: E
---

## The finding

Found by the delta review of PR 9719 (BOXFINISH). Pre-existing, and not
fixed there.

`widen` (`crates/geom-brep/src/props/quad/net.rs:105`) returns
`Interval::from_bounds(x.lo() - pad, x.hi() + pad)`. Both ends round to
nearest, and `from_bounds` takes its ends as given, so an end can land
inside the real `lo − pad` or `hi + pad`: the bracket then misses, by up
to half an ulp, a value the pad was meant to cover.

**How often** (simulated against exact rationals, not reproduced on a
face):

- the reviewer's inputs: the low end lands inside on about 48 % of them;
- 200,000 inputs, `lo` uniform in `[−5, 5]`, width in `[0, 2]`, pad in
  `[0, 1]`: 28.5 % at the low end, 29.0 % at the high end.

**Where it feeds a flux or an area:**

- `props/quad/trimmed.rs:2813` (flux) and `:2838` (area), `:1917` (the
  chord flux's column pad), `:2427` and `:2446` (the area rule's cells);
- `props/quad/patch.rs:469` and `:487`;
- `props/quad/rational.rs:556`;
- `props/quad/area.rs:490` and `:495`.

**The pads themselves are formed to nearest too**, so rounding `widen`
alone does not close this: `column_pad` (`trimmed.rs:1880`, summed at
`:1910`), `vertex_pad` (`:2742`, summed at `:2749`), and the products and
sums written in the calls above (`pad_f`, `boundary_defect * p_bound`,
`0.5 * hu * c.g_u + …`). `vertex_pad`'s chord length is also on
`trim-walk-chord-lengths-are-rooted-to-nearest`.

**The class** (BOXFINISH's log, 2026-12-21 20:50Z): "an interval rebuilt
from mid ± pad at round-to-nearest". PR 9719 fixed the instance in
`topo`'s `props::quad_lane::mid_pad`, and `carried`'s pad sum.

## Fix shape

Add the pad in interval arithmetic, `x + [−pad, pad]`, which rounds each
end outward, and form each pad with `geom_core::interval::add_up` or as
an `Interval` read by `.mag()`. Volume-pad pins may move by ulps.
