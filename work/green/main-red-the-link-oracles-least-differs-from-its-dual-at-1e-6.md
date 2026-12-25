---
id: main-red-the-link-oracles-least-differs-from-its-dual-at-1e-6
kind: issue
title: main red: link::oracle_rows::a_least_keeps_its_values_bits_at_a_dual fails at ε 1e-6
status: open
opened: 2026-12-25
priority: P2
---

Found by the joined-run lane (PR 10816, 2026-12-25), running `topo`'s fast set
at `CAD_TOLERANCE_EPS=1e-6`. It fails the same on main `9b37f8498b`, and passes
at 1e-9 and 1.37e-12. The gate runs 1e-9 alone.

`crates/topo/src/link/oracle_rows.rs:611`: on the segment (−0.4, 0.1, 0.4) to
(0.4, 0.2, −0.4), `trough` false, the dual's tangent of the least is 0.5, and the
one-sided differences at a step of 1e-6 are 0 and −0. The step is then the
band's own zero. Not bisected, and not read further: whether the tangent or the
row's step is wrong is open.
