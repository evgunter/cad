---
id: main-red-the-gather-under-a-union-certifies-in-eight-leaves-with-the-read-door-shut
kind: issue
title: main red: the gather under a union certifies in eight leaves with the read door shut, where its row pins sixteen
status: closed
priority: P2
cost: E
opened: 2026-12-23
closed: 2026-12-24
---

`a_gather_records_its_gate_once_at_every_taker::the_gather_under_a_union_driven_certifies_its_leaves`
(`crates/editor-core/tests/a_gather_records_its_gate_once_at_every_taker.rs:131`,
slow set, default ε) fails on its last pose: read door shut, over ±0.3 rad. All
leaves certify and none is refused, in 8 leaves where the row pins 16.

## Evidence

- Red on main at `42c927aa72` (2026-12-23): probe run 51342022834.
- Red with the identical message in the slow set of PR 9530's CI, run
  51326509861, on `2dbe5f6248` merged with that main.
- Green on PR 9530's branch at `574ec731a2`, whose main is `9a65ba042d`: run
  51280850259.

So a merge between `9a65ba042d` and `42c927aa72` moved it. It is not bisected
and the cause is unknown. PR 10096, which changes how often a gather reads its
body, merged later and was not in either red run; whether the row is still red
with it is not measured.

## What to settle

The doc says the row is red with the read door shut in the shipped drive,
because the door shut needs twice the leaves. With both at 8, the row no longer
tells the two apart. Find what made the shut door need fewer leaves, check the
8 leaves are sound, then pin 8 and pick a width or measure that still
separates the door open from the door shut.

## Closed (2026-12-24, tracker clean-up): fixed

The row now pins 8 leaves at ±0.3 with the door shut, its doc names the cause (`Span::extent`), and ±0.1 (two leaves open, four shut) is what tells the two doors apart.
