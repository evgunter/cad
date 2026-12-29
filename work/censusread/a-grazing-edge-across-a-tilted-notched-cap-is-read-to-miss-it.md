---
id: a-grazing-edge-across-a-tilted-notched-cap-is-read-to-miss-it
kind: issue
title: At one drawn pose a grazing edge that pierces a tilted, notched cap 9e-8 inside its boundary is read to miss it at f64
status: open
opened: 2026-12-29
priority: P1
cost: M
---


Found 2026-12-29 by a seed drawn at random, while verifying PR 11499
(`censusread/spline-face-direction`), and not that PR's: the body has no spline,
and the seed fails the same way with that PR's reading switched off, and on its
builds from before its last two merges of main.

`CAD_FUZZ_SEED=0x2289ce0bb09700ee CAD_FUZZ_EFFORT=1` fails
`census::pierce_fuzz::tilted::a_grazing_edge_across_a_tilted_non_convex_cap_is_read_pierced_where_it_pierces`
(`crates/topo/src/census/pierce_tilted.rs`), with the run at 1e-9 as at 1.37e-12:

```
ε 1e-12 Pose { kind: 0, w: 0.0018381675203272454,
  axis: [0.6543047330375292, -0.6302792940609736, 0.4178915263590403],
  angle: 1.121394752834377, far: (7.887520103058114, 0.20493747780847338),
  aim: (0.5000007927683575, 0.4999995293314988), theta: 1.0096043294167787,
  half: 0.2910718084657695, off: 2.8248098352007172e-11 }:
  8.87496033426369e-8 inside, f64 Nothing, Interval Refused
```

The cap has a V notch, and the edge crosses it beside the notch's tip. The
crossing is 8.9e-8 inside the cap, by the row's own exact measure, at a drawn ε
of 1e-12. `Interval` refuses the pose; `f64` answers that nothing is there.

It is not known yet whether the reading is wrong or the row's truth is.

## Done when

- The pose reads pierced or undecided at `f64`, or the row's measure of it is
  shown wrong and mended.
