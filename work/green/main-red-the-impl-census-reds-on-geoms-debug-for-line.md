---
id: main-red-the-impl-census-reds-on-geoms-debug-for-line
kind: issue
title: main red: hand_written_impl_census reds on geom's Debug for Line, which reads its fields by name
status: closed
opened: 2026-11-24
closed: 2026-12-05
priority: P1
cost: E
---


Found by `from-f64-is-split-by-where-the-number-comes-from` (PR 7721), running the slow-set censuses that read what it changes. `cargo test -p test-utils --test all -- hand_written_impl_census::` on its head (main 9dc5eeaf merged) fails `every_hand_written_walk_is_held_to_its_declaration`:

```text
crates/geom/src/curves.rs:721 impl Debug for Line<T> — reads self.origin with no exhaustive pattern
```

`impl<T: Real> core::fmt::Debug for Line<T>` writes `.field("origin", &self.origin).field("dir", &self.dir.get())` without destructuring `Self`. PR 7721 does not touch `crates/geom/src/curves.rs`; the file's last change on main is cdfbf073 (the conic readers, 2026-11-23). The census is in the slow set, so a PR that does not edit its file never runs it. `the-impl-census-reds-on-two-arrivals-from-pr-7052` (closed) was the same census on two other impls.

## Closed

Still red on main `187e778503` (probe run 47579849135), and the census now lists five impls. `green/census-batch` destructures `Self` in each one:

- `geom` `Debug for Line` (PR #7349, `onehome/carrier-directions`, commit `4051a8801e`);
- `geom-brep` `Debug for ReachBounds` (`reach.rs`, PR #7262, `oneround/turn-lever`);
- `geom-brep` `Debug for Proposal` (`curve_face/cross.rs`, PR #8019, `germ/u4d-spline-arms`). It binds `t`, `bracket`, `point` and `along` to `_`: the first three print through their value-channel getters and `along` is not printed. It now ends in `finish_non_exhaustive`;
- `geom-core` `Debug` and `PartialEq for NodeRecord` (`sym.rs`, PR #7492, `boxfinish/session-state`). `eq` binds the four fields it compares through `own` to `_`.

Apart from `Proposal`'s trailing `..`, every dump prints what it printed before. Verified green on the branch by probe run 47580470802. Notes are on the ONEHOME, ONEROUND, GERM and BOXFINISH logs.
