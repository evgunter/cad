---
id: python-authors-a-path-and-a-sweep
kind: unit
title: Python writes doc.path(...) and doc.sweep(profile, path, heading)
status: closed
closed: 2026-12-06
opened: 2026-12-05
priority: P1
cost: M
---


**Done when.** pncad-py binds a path node, built from a PATHS step chain ended open (`py/path.rs` already binds the steps), and `Node.sweep(profile, path, heading)` / `doc.sweep(...)`. The north-star row asserting `not hasattr(Node, "sweep")` flips; the binding census's G2 gap closes; `docs/GUIDE.md` gains a path-sweep section.

**Tier.** Single STYLE review on Opus 5.5 (binding over a settled shape).

**Added at dispatch (2026-12-06).** It is stacked on PR 8577 (unit 4), which waits on Ev's heading answer. The answer changes the semantics' wording, not the binding.
- Bind `PathFault` (it reaches Python only as prose today) and `PathPlace`.
- Rewrite the stale `SWEEP_FRONTIER` prose that unit 4 left: the north-star audit rows 15, 20–23, 40, 48 and G2; `test_north_star.py` ~2284 and ~4193; `demos/tour/src/teapot.rs:225`; `LIBRARY-DESIGN.md:291`.
- Klein's loop is planar (two tangent arcs). Give it its Python spelling here if it evaluates, and say whether its 270° tangent arc replays as one leg.
- The Python spelling is `Node.path(...)` and `Node.sweep(profile, path, heading)`, inserted with `doc.insert`, as every node is; there is no `doc.path`/`doc.sweep`.

- 2026-12-06 — closed by PR 8596: Python writes `PathDirectedPoint.end()`, `Node.path(open_path)` and `Node.sweep(profile, path, heading)`. `PathFault` and `PathPlace` are bound (`EditError.path_fault`, `EvaluationError.place`). The north-star rows klein and s_duct flip to YES, and G2 is re-scoped to out-of-plane spines. Single STYLE review on Opus; fix pass taken. (PYDOOR orchestrator)
