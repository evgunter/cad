---
id: clearance-spells-an-intervals-midpoint-by-hand
kind: issue
title: clearance.rs spells an interval's midpoint as geom::mid_param(i.lo(), i.hi()) by hand at about six sites, one of 51 across the crates
status: open
opened: 2026-12-09
priority: P4
cost: M
---

## Finding

Raised by PR 8853's review (Opus 5.5, style Q1, likely). `clearance.rs`'s
`direction` reads `geom::mid_param(c.lo(), c.hi())`, and the file holds
about five local `let mid = |i: Interval| geom::mid_param(i.lo(), i.hi())`
closures besides. `rg 'mid_param\(.*\.lo\(\), .*\.hi\(\)\)' crates/*/src`
finds 51 across the crates (geom-brep `ssi/four.rs`, `ssi/certify.rs`,
`ssi/node.rs`, `props/bracket.rs`, `edge_nurbs.rs` among them).
`geom_core::one_line::OneLine::mid` is one home for the same concept on
another type. Each spelling is also an endpoint read the certified
endpoint census counts.

## Owed

One home for "an interval's midpoint" (a method beside `mid_param`, or
on the interval type), and the copies moved onto it. Filed here for
`clearance.rs`'s copies; the cross-crate sweep belongs with whichever
program owns `geom`'s interval vocabulary, and moves there if it wants it.
