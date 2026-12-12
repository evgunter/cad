---
id: hand-spelled-plane-stand-offs-outside-the-section-arms-are-unjudged-for-a-cancelling-sum
kind: issue
title: Thirteen hand-spelled plane stand-offs outside the section arms are unjudged for a cancelling sum
status: open
opened: 2026-12-12
priority: P3
cost: M
---



Filed by `oneround/apex-gap` (PR 9008) from its review's sweep. That
unit moved every plane×carrier section arm in `geom_brep::intersect`
onto the plane's one reading of a point's stand-off (`geom::plane_offset`,
`Real::difference_dot`: error-free differences and products, a
compensated sum). Its review swept for the same shape outside the
unit's files and found the sites below. None of them has been judged
for whether it decides on a cancelling sum. The plain `(x − q)·n` loses
digits exactly when the stated origin `q` lies far from `x` along the
plane, so its terms are the size of `|x − q|` and cancel to the
stand-off. It goes on EMBED's slate because the most sites stand there
(four in `injective.rs`); the rest are on the programs named.

- `crates/topo/src/injective.rs`: four, near lines 7715, 9348, 15119,
  17388 (e.g. `n.dot(self.c - q)`).
- `crates/topo/src/link.rs`: two, near lines 193 and 1761 (`censusread`).
- `crates/topo/src/boolean/ops/interior_cuts.rs` near 359 and
  `crates/topo/src/boolean/slit.rs` near 1716, each decided on
  (the boolean programs).
- `crates/topo/src/shell.rs` near 5005 (`shell`).
- `crates/topo/src/chord_join.rs` near 3951.
- `crates/topo/src/rim_wedge.rs` near 1210 (`germ`, `splice`).
- `crates/topo/src/wedge_reach.rs` near 788 (unowned).
- `crates/geom-brep/src/plane_eq.rs` near 257,
  `a.normal.dot(b.origin − a.origin)`, the plane pair's coincidence
  reading: two origins, each of which can be stated far (unowned).

Settles when each is judged: well conditioned where it is read (its two
points are near each other by construction), or read through
`geom::plane_offset` with a far-stated row against the exact oracle
(`crates/geom-brep/tests/shared/stand_off.rs` for geom-brep's).
