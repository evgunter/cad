---
id: face-frame-and-edge-frame-hand-out-an-origin-and-directions-that-the-kernel-picked
kind: issue
title: face_frame and edge_frame hand out an origin, a u direction and an edge direction that the kernel picked, as if they were facts of the part
status: open
opened: 2026-12-26
priority: P1
cost: M
design: true
refs: [answers-that-turn-on-something-the-kernel-picked]
---


Found by the TOPO orchestrator's search for answers that turn on something the kernel picked (2026-12-26, `122462aba6b`, eps 1e-9, through `pncad-py`). The list is `work/topo/answers-that-turn-on-something-the-kernel-picked.md`.

## What is wrong

`edge_frame` and `face_frame` (`crates/editor-core/src/names/interrogate.rs`, over `face_pose` and `edge_pose` in `crates/topo/src/readback.rs`), and Python's `Evaluation.edge_frame` and `face_frame`, return the stored origin, `u_ref` and direction. None is fixed by what was written, and none is labelled a convention.

**Run:** two stacked rods. The wall's origin is at height 0, 1 or 2, and its axis is +z or -z, by member order and by which rod was turned over. A box's edges run differently in each of four ways of making it.

**Who already works around it:** `tests/test_draft.py` and `tests/placing.py` (`crates/pncad-py`) and `mate/corner.rs` each flip the direction by hand. `peg_walls` in `demos/tour/src/twopeg.rs` compares origins.

## The question

Give out the locus alone (a plane's outward normal and offset, an axis line without a point or a sense), or keep the frame under a name that says that it is the chart's?
