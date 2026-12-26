---
id: a-wall-pieces-images-are-held-apart-from-the-curve-they-were-read-from
kind: issue
title: A wall's piece images are held apart from the curve they were read from, and read once less often than the cache promises
status: open
opened: 2026-12-08
priority: P3
cost: E
---


## Finding

From the review of PR 8782 (Fable 5.2, single FULL). These are style findings; none affects correctness.

- **An invariant held by convention.** `copy_misses(h, pieces, ..)` (`crates/topo/src/injective.rs` ~:11799) is correct only when `pieces == piece_images(h, span)` for the same `h`. Its two callers (`quadrant` ~:11719, `walk_from_vertex` ~:12144) each hand-roll a lazy `Option` cache. One value carrying both the curve and its images would hold the invariant by type.
- **"Read once" is looser than it says.**
  - In `wall_told` (~:5814-5832, `unmoved` ~:8431), `h.at(t)` is evaluated three times per piece, and `at(m)` and `rate` twice each. `rate` computes both axes and keeps one.
  - In `quadrant` and `walk_from_vertex`, `curve_reach` evaluates the same 64 boxes that `piece_images` evaluates again.
- **Two verbs and two cache idioms for one translation.** `moved(.., shift: Interval)` (~:8443) and `shifted(.., k)` (~:10106) both translate by whole turns. `wall_told` caches eagerly while the callers of `copy_misses` cache lazily.
- **Not measured.** `graph_beside`'s per-copy `hs.narrow` (~:13499) was left unfixed, on reasoning rather than measurement.
