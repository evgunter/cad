---
id: a-direction-picture-answers-ball-of-and-near-it-cannot-mean
kind: issue
title: The direction picture implements Picture::ball_of and Picture::near, which mean nothing for a direction
status: open
opened: 2026-12-11
priority: P3
cost: M
---


Filed by PR 8333's second fix pass (style). `Picture::ball_of` and `Picture::near` (`crates/topo/src/link/picture.rs`) are the point picture's ball and its draw-in; `impl Picture<T> for Dir<T>` answers `()` and `None`, read by the generic readers (`rest::sectors_material`, `crosses_in_ball`) as 'no ball to confirm in'. Wanted: the ball on the point picture's own trait (or on `Pictured`), the generic readers taking a confirmation the picture supplies, so a direction has no method it cannot mean.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).
