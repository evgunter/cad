---
id: a-span-stopped-short-of-a-shallow-crossing-loses-its-root-at-half-the-stops
kind: issue
title: A span stopped short of a shallow crossing loses its root (neither read nor refused) at about half the stops near it
status: open
opened: 2026-12-15
priority: P1
refs: [9006]
---

`geom_brep::curve_face::composite::end_window_rows::a_refused_stop_loses_no_root_of_the_span`
(`crates/geom-brep/src/curve_face/composite/end_window_rows.rs:185`)
reads one stop, `0.369_999_985_700_528_2`, of the cylinder `r = 0.25`
met at the sine `1e-5` (`NEAR`), at a band of `2e-13`, and holds that
the root `≈ 0.369 999 985 700 528 1` inside `[0, stop]` is either read
by a held bracket or refused over a window that holds it. Scanned at
41 stops `stop + k·2e-10`, `k = 0..40` (every one past the root), the
walk answers neither, the root lost, at most of them, on main:

- **main `9ace174d45`**: refused (a window holds the root) at 11 stops
  (`k` = 0, 1, 12–15, 26–28, 39, 40), read at 10 (`k` = 6–8, 19–21,
  32–35), **lost at 20** (`windows 0 read false refused false`).
- **PR 9006's head** (the squaring mints' cross form, which moves the
  cylinder's frame bits): refused at none, read at the same 10, **lost
  at 31**, the pinned stop (`k = 0`) among them, so the row goes red
  there.

Both trees lose the root at stops neighbouring the pinned one; the row
samples one stop, which on main happens to refuse. The walk's
contract (a refused stop loses no root of the span) is not held.

Reproduce: add to `end_window_rows.rs`

```rust
#[test]
fn zz_stop_probe() {
    let fx = straight(("cylinder", (0.25, 0.0)), 1e-5, (3, 2e-5, 0.37), (NEAR, Tol::witness()));
    let root = exact_root(&fx.0, &fx.1, (0.369, 0.371)).unwrap();
    let band = Band::linear_at(Tol::witness(), 2e-13).unwrap();
    for k in 0..=40 {
        let stop = 0.369_999_985_700_528_2 + f64::from(k) * 2e-10;
        let walked = walk(&fx, (0.0, stop), band);
        let read = walked.held.iter().any(|held| holds(bracket(held), root));
        let refused = walked.windows.iter().any(|&(w, _)| holds(w, root));
        println!("{k}: read {read} refused {refused}");
    }
}
```

**Acceptance**: at every such stop the root is read or refused (the
row swept over stops rather than read at one).
