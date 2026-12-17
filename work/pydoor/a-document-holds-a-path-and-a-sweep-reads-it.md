---
id: a-document-holds-a-path-and-a-sweep-reads-it
kind: unit
title: editor-core: a Path kind and node, and Node::Sweep reads a profile, a path and a heading
status: closed
closed: 2026-12-06
opened: 2026-12-05
priority: P1
cost: M
---


The document half of the ruling on PR 8438.

**Done when.**
- `VarKind::Path` exists, with a node that holds a PATHS program ending open (the open chain from `a-paths-program-ends-open-as-a-planar-chain`). It has its f64 prepare and its lane replay, like a profile node's.
- `Node::Sweep` is `{ profile, path, heading }`: `path` is kinded `Path`, and `heading` is an `Angle` slot read as revolve's `axis_heading` is. `stations` goes, along with `SlotId::Stations` everywhere it is Sweep-only. `VDegree` stays, because Loft uses it.
- Every site in the exploration's list is re-spelled: slot tables, `refactor.rs`, `edit.rs`, witnesses, the golden `slot_tables.txt`, tests that used `Stations` as their sample Count slot, the viewer's `panel_edits`/`combine_ops`/`session`, and pncad-py's `slot_word`/`tags`/`node_kind`.
- The checked-in `intent_s2_b/pre_b_families.json` is regenerated or its Sweep re-cut. The save format carries no version, so say what moved.
- `wire_sweep` may still refuse, with `SWEEP_FRONTIER`'s text saying the build is the next unit.

**Ground.** DOCTAIL's (`crates/editor-core`), BIND's (`crates/pncad-py/src/py/*`), and the viewer's: crossings; announce them in the PR.

**Tier.** Single FULL review on Opus 5.5. A new kind threads through the kind system, the edit door and serialization.

- 2026-12-06 — closed by PR 8548: `VarKind::Path` and `Node::Path` hold a PATHS program ending open (one chain, no frame, checked by `path_fault` at insert, `SetProgram` and load), evaluated per lane like a profile. `Node::Sweep` is `{ profile, path, heading }` and still refuses at `SWEEP_FRONTIER`. Full Opus review; fix pass taken (path words for a path's refusals, a separate `Closes` fault, a shared lane-refusal helper, `pre_b_families.json` deleted). (PYDOOR orchestrator)
