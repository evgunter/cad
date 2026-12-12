---
id: frame-point-at-speaks-a-second-refusal-vocabulary
kind: issue
title: Frame::point_at takes a Tol and refuses FrameError where its sibling constructors take a Band and refuse AxisRefusal: two refusal vocabularies in one constructor family
status: open
opened: 2026-12-05
priority: P3
cost: E
---


Filed from BIND's façade audit, PR 8479. That PR moved `Frame.point_at`'s composition out of
`crates/pncad-py/src/py/place.rs` into `editor_core::Frame::point_at` (`crates/editor-core/src/placement.rs`).
The move was mechanical: it forwards to `geom_core::linalg::frame::point_at`, takes a `Tol`, and
returns `geom_core::FrameError`.

Its siblings in the same `impl Frame`, `rotate_then_translate` and `rotate_by_turns_then_translate`,
work differently:
- they take a `Band`;
- they decide their direction through `crate::eval::unit_direction` under `PLACEMENT_AXIS_ROLE`;
- they refuse `AxisRefusal`, which carries the evaluation layer's `NodeRefusal`.

So one family of frame constructors has two refusal vocabularies. The Python side projects them
through two different error classes: `frame_err` for `point_at`, and `edit_err` via
`EditError::from` for the rotate pair.

What fixing it is: either bring `point_at` onto the family's posture (`Band`, the direction door,
`AxisRefusal`), or rule that it stays a geom-core frame. In both cases say it in `Frame`'s docs.
