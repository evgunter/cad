---
id: main-red-the-pinned-corner-wall-at-interval-refuses-uncertified-departure-not-collapsed-chart
kind: issue
title: Main red (slow set): sweep's a_pinned_corners_wall_refuses_at_its_collapsed_side_at_interval refuses Uncertified { arm: Departure } where it pins CollapsedChart
status: closed
opened: 2026-12-13
closed: 2026-12-19
priority: P1
cost: M
---


Found by `boxfinish/two-doors` (PR 9104), whose diff edits `crates/sweep/tests/a_wall_against_itself_at_its_collapsed_side.rs` (a fixture rename), so the slow set ran it. It is red at `origin/main` 209bca61a4: measured in a clean worktree, `cargo nextest run -p sweep -E 'test(a_pinned_corners_wall_refuses_at_its_collapsed_side)' --run-ignored all`.

- `..._at_f64` passes.
- `..._at_interval` panics at `a_wall_against_itself_at_its_collapsed_side.rs:181` with `Refused(Uncertified { a: FaceKey(3v1), b: FaceKey(6v1), shared: Vertex(VertexKey(1v1)), arm: Departure })`, where the row pins `CollapsedChart`.

`work/embed/a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate.md` holds the design the row pins. This row is only that the pin does not hold at `Interval` on main.

2026-12-19: closed as a duplicate of `main-red-a-pinned-corners-wall-at-interval-refuses-on-the-departure-arm-not-at-its-collapsed-chart`. That row was filed the same day for the same refusal, and PR 9519 closed it on 2026-12-17 (found by PR 9104's review).
