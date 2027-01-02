---
id: random-corners-draws-a-clear-pair-that-a-coarse-band-leaves-unread
kind: issue
title: link::lens_rows::random_corners_rest_only_apart is red at ε 1e-6 on a seed whose clear pair reads in band
status: open
opened: 2026-12-29
priority: P3
cost: E
---

## Finding

Red on main at eaa65f58a0e, at `CAD_TOLERANCE_EPS=1e-6` and
`CAD_FUZZ_SEED=0x59097321caeeefe5`, effort 1 (probe run 52564067820). It was
drawn on PR 11070, whose head fails at the same draw in the same words
(run 52564093977):

```
79: Corners { rod: [135.81300665781248, 314.2456297829225], seam: None,
  bore: [231.01838260876696, 420.87200937542605], hollow: true,
  swapped: false, walls: Tori } is clear: Unread(InBand)
```

The row (`crates/topo/src/link/lens_rows.rs`, `random_corners_rest_only_apart`)
asks a clear pair to rest. The answer is a refusal and not a wrong verdict, so
nothing unsound passes. No other ε was tried at this seed.

**The cause is not traced.** Two margins of this draw are thin beside what the row
leaves out. The rod's corner is 1.57° off half a turn, where the row skips a
corner within 1.5° "which a coarse band may not build". The rod's first
end is 0.81° off a diagonal, where it skips one within 0.5°.

## Done when

It is known which reading is in band. Then the row leaves out what a band of 1e-6
cannot read, by a margin that follows ε, or the reading is mended. The row
passes at this seed and at the three ε.
