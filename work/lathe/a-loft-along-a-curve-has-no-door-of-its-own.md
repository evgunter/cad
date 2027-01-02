---
id: a-loft-along-a-curve-has-no-door-of-its-own
kind: issue
title: A loft along a curve has no door of its own, so each caller writes out its four steps
status: open
opened: 2027-01-02
priority: P2
cost: M
---


Found by the review of PR 12500 (2027-01-02).

## What

One section lofted along a curve takes four steps, and each caller writes
them all: the start frame, `sweep_places`, a copy of the section for each
place, and `loft_body`. They stand in five places:

- `loft_along` (`crates/sweep/src/test_support.rs`), which the kernel's suites
  call;
- `on_a_path` (`demos/tour/src/springs.rs`);
- the twisted duct (`demos/tour/src/skinned.rs`);
- `lofted_loop` (`demos/tour/tests/common/rim_tangent_loft.rs`);
- `crates/pncad/examples/sweep_start_frame_and_roll.rs`.

A demo has to spell them out while a user must. The question is whether a user
should. The first step is a row already,
`sweep-body-makes-every-caller-derive-its-start-frame`, and a door for the
whole may answer it. Such a door says in its name that it is a loft: it goes
through the copies and promises nothing of the curve between them
(`crates/sweep/README.md` `[sweep.frame]`).

## Done when

A caller writes a loft along a curve in one call, in Rust and Python, or this
says why four steps are right.
