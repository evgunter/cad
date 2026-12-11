---
id: a-thin-lemon-wedges-cap-edge-is-limb-2s-kernel-limit-at-1e-12
kind: issue
title: A thin lemon wedge's cap edge refuses limb 2's KernelLimit on its spindle at ε 1e-12
status: open
priority: P3
cost: M
opened: 2026-12-07
---


## What

The lemon of half-length 1 profiled by one arc of bulge `0.02` from
`(0, −1)` to `(0, 1)` and back down the axis, revolved by `π + 0.5`,
refuses at ε `1e-12` at its edge description's certificate:

```
Op { source: DescriptionUncertified { edge: EdgeKey(2v1),
  error: AnalyticRung3(KernelLimit { operand: Spindle,
  bound: 1.9008337697472632e-12, width: 5.688505222423155e-14,
  extent: 2.0000999975001346 }) } }
```

Limb 2's upper bound over the edge (`crates/geom-brep/src/edge_nurbs.rs`
`upper_bound`) reads `1.9e-12` against a band zero of `1e-12`, so it
is the kernel's limit rather than a measured miss. The whole lemon
builds at `1e-12`, and the wedge builds at `1e-9` and `1e-6`. The
edge is on the wedge's cap, a meridian of the spindle sheet.
Measured on `tesslane/rectangle-faces` (unit 6) at head `1b4433d267`;
pinned there by `crates/mesh/tests/a_thin_lemons_poles_are_its_rows.rs`
`lemon`, which stands the row down on exactly this refusal at `1e-12`
and is red on any other.

Adjacent: `limb-2s-floor-on-a-sheet-reads-the-whole-torus` (limb 2 on
a spindle sheet reading the whole torus's distance); whether this
bound is that whole-torus reading is not measured.

## Done when

The wedge builds at `1e-12`, or the refusal is shown to be the
bound's honest width on this carrier and the row says so.
