---
id: a-mate-on-an-axis-reads-an-upper-end-as-a-sign-past-the-read-door
kind: issue
title: mate::solve::on_an_axis reads a value's upper end as a sign at Sym<Interval>, past the read door
status: open
priority: P2
opened: 2026-12-13
cost: E
---

`crates/editor-core/src/mate/solve.rs:443` (`on_an_axis`) decides a
direction's sign as `e.upper() < 0.0`, and `(T::zero() - e).upper() < 0.0`
beside it, at every `SolveScalar`. At `Sym<Interval>` `upper` is the value
channel's upper end (`crates/editor-core/src/eval/mod.rs`, `impl
SolveScalar for Sym<Interval>`, through `Sym::value`), so the sign of a
coordinate over a box is read on the value alone: a coordinate whose
expression the read door would settle and whose value straddles zero
reads `None` here (no axis), and the mate takes the general path.
ERROR-DESIGN E12 puts a margin's sign over a box through the door
(`crates/geom-core/src/sym/read.rs`).

Found by the read door's review (PR 8459); it predates the door. The
reason on `SolveScalar::upper`'s `#[expect(clippy::disallowed_methods)]`
now says that it reads a sign here. The fix is a margin decided through
`Decide::sign_within` (`k_stats::decide`) in place of the comparison.
(BOXFINISH read-door lane)
