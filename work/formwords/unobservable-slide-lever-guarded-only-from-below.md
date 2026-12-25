---
id: unobservable-slide-lever-guarded-only-from-below
kind: issue
title: The unobservable report's pose-slide lever is guarded only from below, and its box bounds assume the pose stays in the box
status: open
opened: 2026-12-04
priority: P3
cost: M
---


Found by the delta review of PR 8017 (`formwords/unobservable-over-the-box`,
head 22a7c861; merged), after it was judged mergeable. Line numbers are at that head.

- **Slide lever guarded only from below.** If `Arm::over_the_session_box`
  levers the pose slide at ×2 (`crates/editor-core/src/mate/coset.rs:547-551`),
  no row goes red at any ε: ε/1e4·2D ≈ 0.69ε still reads as "named". An
  over-long slide lever reports fewer unobservables and nothing catches it.
  It needs a row whose slide sits between D and 2D of tilt.
- **Bounds assume the pose is in the box.** The slide bound |by| ≤ D and
  the spin bound (an in-box point within D of the line) hold only while
  `by` and the spin line stay inside the session box. Nothing in
  `pose_move` (`mate/unobservable.rs`) reads or checks either. A pose
  variable slid out of the box, or a spin line that misses the box, would
  break them.
- **Words.** The `mate_axis_point_offset` words (`mate.rs:1164-1165`)
  still read "whether a mate's point lies on its axis". The site now
  decides whether a half-turn leaves the point in place, on twice the
  offset.
- **Style.** The diameter is spelled `reach(reach(0.0))`
  (coset.rs:549-550), a fourth box-lever spelling. That class is already
  scheduled in `work/oneround/lever-session-box-…`. `times: f64` only ever
  takes 1 or 2, and a move-kind enum would say what they mean. Two spin
  levers in one file differ in their invariance: the pose spin over 2D,
  and the value spin over 2(reach + |point|) (unobservable.rs:185-189).
