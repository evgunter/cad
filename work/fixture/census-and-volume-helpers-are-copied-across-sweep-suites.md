---
id: census-and-volume-helpers-are-copied-across-sweep-suites
kind: issue
title: fn census and fn volume are copied verbatim across the sweep suites
status: open
opened: 2026-11-29
priority: P4
cost: E
---


Two test helpers are spelled per suite in `crates/sweep/tests/`, and
PR 7868 adds one more of each
(`a_rod_pair_fillets_its_cylinder_cylinder_creases.rs`):

- `fn census(body: &Body<f64>) -> (usize, usize, usize)`, the
  `(vertices, edges, faces)` count, in 21 files. Hashing each body
  gives 7 identical copies, then 3, then 2, and the rest differ only
  in formatting or scalar.
- `fn volume(body: &Body<f64>) -> f64` in 33 files. Most are the same
  `topo::mass_properties(&topo::test_support::finished(..),
  tol(), topo::test_support::pinned_resolution(tol()))` read, with an
  `assert_eq!(p.enclosure.volume_pad, 0.0, ..)` that some copies keep
  and some drop. The largest identical group is 5, then 4, 3, 3.
  `topo::test_support::pinned_volume` (`crates/topo/src/lib.rs`)
  already does most of this.

Found by `grep -l "fn census(" crates/sweep/tests/*.rs` and
`grep -l "fn volume(body: &Body" crates/sweep/tests/*.rs`, then an md5
of each function body. Blind spot: the same read spelled under another
name, such as `vol`, `enclosed_volume` or an inline `mass_properties`
call. That grep was not run.

The fix is one home in `sweep::test_support`, or reuse of
`pinned_volume`, with the closed-form-inventory assertion kept as an
explicit variant. The question for whoever takes it is whether
`volume_pad == 0` is part of the helper or a separate check.

- 2026-12-24 — P4, from P3: it is duplication in test helpers, with no wrong answer behind it (`work/README.md`, Priority: P4).
