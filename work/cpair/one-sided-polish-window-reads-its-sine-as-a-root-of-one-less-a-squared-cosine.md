---
id: one-sided-polish-window-reads-its-sine-as-a-root-of-one-less-a-squared-cosine
kind: issue
title: polish's one-sided window takes g = √(1 − cos²) of two half-tangents
status: open
opened: 2026-12-11
priority: P3
cost: E
---

Found by `oneround/sine-pose`'s sweep for a sine formed as `√(1 − c²)`, which loses digits as `c` nears 1: `√(1 − (1 − η)²)` is `√(2η)` known only to about `√u` absolutely when `c` itself is rounded.

`crates/geom-brep/src/curve_pair/polish.rs`, `one_sided`: `g = √(1 − max(u·v, 0)²)` of the two unit half-tangents, the sine of the angle they part by, sizes the window. For nearly parallel half-tangents it is quantised at about `√(2u)`, so the window is sized by the rounding of `u·v`, not by the angle; `‖û × v̂‖` reads it to its own size.

