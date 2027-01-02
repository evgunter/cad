---
id: engine-leaves-does-not-count-self-arms-in-an-impl-of-an-engine-type-outside-it
kind: issue
title: engine-leaves.sh does not count an engine's items spelled Self:: inside an impl of an engine type written outside the engine
status: closed
opened: 2026-11-03
closed: 2026-12-27
priority: P3
cost: E
refs: [6451]
---

Found in PR 6451, where a lane briefly held `census.rs`'s `names-boolean` pin by doing exactly this, and the review caught it.

`scripts/gates/engine_leaves.py` counts every occurrence of an engine item by its own name, and its header refuses second names outright ("by name is sound only while every item is spelled by its own name"). One second name is not refused, though, and not counted either.

An inherent `impl crate::line_runs::FaceUnread { ... }` block written in `crates/topo/src/census.rs` names the engine type once, in its header. Every arm inside it is spelled `Self::Trim`, `Self::Placement(..)` and so on, and the counter skips any name under a `Self` head ("it counts unless H is `Self`"). So code outside an engine can name any number of the engine's variants and associated items at a cost of one site. The docstring's "WHAT IT CANNOT SEE" lists the reverse case (a method an engine declares on a type outside it), not this one.

Fix: inside an `impl` whose self type is an engine item, written in a file outside that engine, count each `Self::` occurrence as a site of that item, or refuse such an impl the way an alias is refused. Add a selftest plant of the shape.

Moved from GUARD to CIW on 2026-11-20, by `git mv`, when GUARD merged into CIW: GUARD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one CIW carries.

- 2026-11-22 — **Re-banded P2 → P3 by CIW triage.** This is a gate matcher hole, caught once by review (PR 6451). Counting `Self::` inside a foreign impl is a token-pass change inside the existing `scripts/gates/engine_leaves.py` with negligible run-time cost. It does not drive fix cycles.

**Closed 2026-12-27.** The gate is deleted. An engine's insides are private to
it, so an `impl` of one from outside does not compile.
