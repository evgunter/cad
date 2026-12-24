---
id: ruled-pivot-levers-cosine-is-a-root-of-one-less-a-squared-sine
kind: issue
title: extent::ruled_pivot_lever forms the tilt's cosine as √(1 − c²)
status: closed
opened: 2026-12-11
closed: 2026-12-24
priority: P3
cost: E
---

Found by `oneround/sine-pose`'s sweep for a sine formed as `√(1 − c²)`, which loses digits as `c` nears 1: `√(1 − (1 − η)²)` is `√(2η)` known only to about `√u` absolutely when `c` itself is rounded.

`crates/geom-brep/src/extent.rs`, `Reach::ruled_pivot_lever`: `cos = √(1 − c²)` of `c = a·n`, handed to `turn_lever` to size the ruled frame's lever. For a plane nearly square to the axis (`c` near 1) it is known only to about `√(2u)`. It sizes a lever, not a verdict, so its error reaches a decision only through that length; the census's U7 holds `turn_lever` itself.

## Closed (2026-12-24, tracker clean-up): merged into `the-ruled-pivot-lever-reads-a-planes-stand-off-from-its-stated-origin`

Both rows re-pose the same function, `Reach::ruled_pivot_lever`. The cosine is carried there.
