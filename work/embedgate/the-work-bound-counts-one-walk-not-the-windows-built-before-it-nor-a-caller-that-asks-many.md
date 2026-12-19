---
id: the-work-bound-counts-one-walk-not-the-windows-built-before-it-nor-a-caller-that-asks-many
kind: issue
title: The question's work bound counts its walk's frame from the walk's opening, not the windows built before it, nor a caller that asks many questions
status: open
opened: 2026-12-17
priority: P3
cost: M
---


## Finding

`Budgets::max_decisions` (`crates/topo/src/clearance.rs`) is read on the frame that `Sweep::run` (and `min_separation`) opens around its whole body. Its count from zero is that question's: the roots' seeding, the candidates' pruning and the walk's tasks. Two things are outside it:
- **The windows the question is read on.** `embedded_asking` builds its windows (`lane.windows_tied`) under an `unlogged("F41")` frame of their own, before `Sweep::run` opens its frame. That work is counted on a sibling frame and charged to no bound.
- **A caller that asks many questions.** Each `Sweep::run` / `min_separation` call has its own bound. A caller that loops over them, such as a reading that asks per face or per operand, has no combined bound.

For the at-rest gate, one body's injectivity question is one `embedded_asking`, which is one `Sweep::run` and one walk. So today the bound is per question there, less the windows' work. Found in PR 9539's review (Opus A4 / B7).

## What closes it

Each question states where it opens (`embedded_asking`, `min_separation`, and any caller asking several questions as one), and the bound is read on a frame opened there, windows included. Or the windows' and callers' work is shown bounded by its own budgets, pinned. This is the ratified per-question clause's to settle, alongside its `[ev]` PR.
