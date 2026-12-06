---
id: python-authors-a-path-and-a-sweep
kind: unit
title: Python writes doc.path(...) and doc.sweep(profile, path, heading)
status: parked
blocked_on: [node-sweep-evaluates-along-its-path]
opened: 2026-12-05
priority: P1
cost: M
---


**Done when.** pncad-py binds a path node, built from a PATHS step chain ended open (`py/path.rs` already binds the steps), and `Node.sweep(profile, path, heading)` / `doc.sweep(...)`. The north-star row asserting `not hasattr(Node, "sweep")` flips; the binding census's G2 gap closes; `docs/GUIDE.md` gains a path-sweep section.

**Tier.** Single STYLE review on Opus 5.5 (binding over a settled shape).
