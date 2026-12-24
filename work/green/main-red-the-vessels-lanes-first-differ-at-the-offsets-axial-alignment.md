---
id: main-red-the-vessels-lanes-first-differ-at-the-offsets-axial-alignment
kind: issue
title: Main red (slow set): the vessel's two lanes first differ at the offset's axial alignment, not at the listed decision
status: open
opened: 2026-12-24
priority: P2
cost: E
---

`crates/editor-core/tests/the_lanes_record_alike_at_the_nominal_interval.rs:119`,
the row `vessel`, fails at the default ε. The first entry at which the
`f64` lane's record and the box lane's differ is not the listed one:

| | `f64`'s entry | the box lane's |
| --- | --- | --- |
| read | `topo::OffsetAxialRead::Alignment:Zero:Choice` | `geom_brep::SessionBoxRead::Reach:Positive:Choice` |
| listed | `geom_brep::SphereFaceRead::CircleOn:Zero:Choice` | the same |

Read on a clean checkout of main at `52da9c6e1`. The row passed in the
scheduled nightly of 2026-12-23 (run 51255719130, head `d35fffba5`).
PR 10256 changed `crates/topo/src/offset_axial.rs` between the two; that it
is the cause is not checked.

Done when the merge is named, and the row lists the difference that stands
or the lanes agree there.
