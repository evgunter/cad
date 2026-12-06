---
id: main-red-bounds-census-has-no-line-for-topo-separations-misses
kind: issue
title: main red: geom-core's bounds_census has no roster line for topo::separation's misses (a sole T: Bounds door)
status: closed
opened: 2026-11-24
closed: 2026-12-05
priority: P1
---


Found by `from-f64-is-split-by-where-the-number-comes-from` (PR 7721), running the slow-set censuses that read what it changes. `cargo test -p geom-core --test all -- bounds_census::` on its head (main 9dc5eeaf merged) fails `bounds_census::every_sole_bracket_bound_door_is_in_the_roster`:

```text
the sole-bracket-bound roster no longer matches the tree.
  arrived or moved (owe a roster line WITH its disposition): [
    ("crates/sweep/src/blend/reach.rs", "crossing"),
    ("crates/topo/src/separation.rs", "misses"),
]
```

`reach.rs` `crossing` is the red the scalar lane already knows. `separation.rs` `fn misses<T: Bounds>(hull: &Aabb, p: Point3<T>) -> bool` is new: it arrived on main with commit b18870a5 ("separation: the reversed-order placement row reads containment back; ...") and the roster in `crates/geom-core/tests/bounds_census.rs` has no line for it. PR 7721 does not touch `separation.rs`. The census is in the slow set, so only the nightly and a PR that edits its file run it.

## Closed

Already green on main `187e778503`: probe run 47579849135 (`slow=true`) passes `geom-core::all bounds_census::every_sole_bracket_bound_door_is_in_the_roster`, so both `separation.rs` `misses` and `reach.rs` `crossing` now have roster lines. The lines landed with GREEN's PR #8086 (`green/p1-batch-a`, commit `8f85dbf5bb`), which did not close this row. Closed by `green/census-batch`.
