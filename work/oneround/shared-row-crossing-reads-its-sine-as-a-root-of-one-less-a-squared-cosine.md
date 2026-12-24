---
id: shared-row-crossing-reads-its-sine-as-a-root-of-one-less-a-squared-cosine
kind: issue
title: row_contact's shared_row_crossing decides a sine formed as √(1 − cos²) of an enclosure's bound
status: closed
opened: 2026-12-11
closed: 2026-12-24
priority: P3
cost: E
---

Found by `oneround/sine-pose`'s sweep for a sine formed as `√(1 − c²)`, which loses digits as `c` nears 1: `√(1 − (1 − η)²)` is `√(2η)` known only to about `√u` absolutely when `c` itself is rounded.

`crates/geom-brep/src/row_contact.rs`, the end of `shared_row_contact` (`shared_row_crossing`): `sine = √(1 − cos_bound²)`, `cos_bound = ha.dot_sup(hb)`, decided positive levered at the extent. Near parallel the sine is quantised at about `√(2u)`, so a crossing whose rows part by less than that reads its sine as zero or as that quantum, and a definite verdict near the band rests on the root, not on the rows. The same sine is a cross product of the two directions (`crate::tangent::normal_sine`, used three lines above), read to its own size.

## Closed (2026-12-24, tracker clean-up): moot

`shared_row_contact`, its `cos_bound` and `dot_sup` are gone from `crates/geom-brep/src`, so no crossing reads its sine this way in `row_contact.rs`.
