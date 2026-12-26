---
id: a-donut-unites-with-a-prism-in-one-operand-order-only
kind: issue
title: A donut united with a prism that it bulges out of builds with the prism first and refuses with the donut first
status: closed
opened: 2026-12-25
priority: P1
cost: M
branch: cpair/donut-either-order
closed: 2026-12-26
---

**Measured** on main `40be0580752`, `f64`, ε 1e-9. A needless refusal, and no
wrong answer.

The donut has `R = 1.5` and `r = 0.5` about `y`. The prism runs along `y` from
-1 to 1, over the hexagon (-1.8, 0), (-1, -2.5), (1, -2.5), (1.8, 0), (1, 2.5),
(-1, 2.5) in `x` and `z`, so the donut stands out of it at its two sharp ends.

- `topo::union(prism, donut)` builds: 28.827 m³, two torus faces.
- `topo::union(donut, prism)` refuses, `Join(BooleanJoin(Escalated …))` at
  `geom_brep::MeetRead::Stretch` (`stretches`,
  `crates/geom-brep/src/curve_pair.rs`), with the enclosure [3.6e-11, 4.2e-7].

Which two curves are read, and in which of their stretches, was not looked into.
Nor was whether the join's order or `meet`'s own order of its two spans is what
differs. This row is here because the reading that stays open is the curve
pair's. If the fault is the join's, it belongs beside
`crates/topo/src/boolean/carrier_cross.rs`.

Both orders run as `crates/sweep/examples/two_torus_regions_probe.rs` on
`scalar/probe-two-torus-regions`. Found by SCALAR (2026-12-25).

**Closes when** both orders build the same body.

## What it was

**The join's reading, and not the pair's order.** The two sections divide the
donut's skin in turn, and `path_ring_side` (`crates/topo/src/chord_join.rs`)
says which piece holds the other section's loop. It ran paths to points of the
face that was left. With the donut first no path decided. Two of them ran a
meridian onto a section at the outer equator, where the two are tangent, and
`meet` refuses there, so that refusal stood. Why the prism first found a path
that decides was not traced.

**PR 11206 cured it**, by reading from the piece's own boundary: donut first
refuses at that PR's first parent and builds at its merge. `meet` refuses the
pair with its two spans in either order, then and now, which is
`two-splines-tangent-on-one-side-at-a-shared-end-escalate-beside-it`.

The row's pose, both orders, is
`crates/sweep/tests/a_donut_and_a_prism_unite_in_either_order.rs`.
