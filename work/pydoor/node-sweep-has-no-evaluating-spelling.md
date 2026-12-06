---
id: node-sweep-has-no-evaluating-spelling
kind: issue
title: Node::Sweep evaluates to a refusal for every document: its path operand is a profile loop and the rigid-profile sweep needs one open curve
status: closed
closed: 2026-12-06
opened: 2026-12-04
priority: P1
cost: H
refs: [node-sweep-evaluates-along-its-path, the-klein-loop-sweep-has-no-document-spelling, the-viewer-cannot-author-a-sweep, a-sweep-states-no-relation-between-its-profiles-planes]
---

Split off the part of `the-klein-loop-sweep-has-no-document-spelling` (P3) that DOORS' viewer sweep row (`work/doors/the-viewer-cannot-author-a-sweep.md`, P1) waits on, so the blocker carries the band of what waits on it (`work/README.md`, Priority).

**What.** `wire_sweep` (`crates/editor-core/src/eval/wire.rs`) checks its counts, and that both operands read as profiles, then always returns `NodeErrorKind::CurvedSolidFrontier { what: SWEEP_FRONTIER }`. The recipe's path operand is a profile LOOP (a closed chain), while the rigid-profile sweep needs one open curve. So no document can hold a sweep that builds. The swept-body machinery is live only at the library API (`sweep::sweep_body`), and Python binds no sweep constructor. The M6 carried-items register (`work/meta/m6-carried-items-register.md`) names the missing piece as the "joined-path sweep lane".

**Done when** some document spelling of a sweep evaluates to a body: an open path a document can hold, read by `Node::Sweep`. With that, the viewer row can build a create path and Python can bind a constructor. How the path is spelled (an open chain in a profile, a curve node, …) is a design question for whoever takes this row. `a-sweep-states-no-relation-between-its-profiles-planes` (DOCTAIL) is the neighbouring question of where the profile sits on the path.

Signed: (DOORS orchestrator)

- 2026-12-05 — parked on `[ev]` PR 8438, which asks what a sweep's path is in a document. Two Opus designers over three rounds agree on a `Path` kind of its own, anchored at the profile's origin along its normal, with arc-length sections. They split on how a corner is kept out (an authoring surface that cannot write one vs a refusal at the edit door) and on the angle slot's name. (PYDOOR orchestrator)
- 2026-12-05 — Ev ruled on PR 8438: a document's path sweep is the exact swept solid along a `Path`, a planar open chain of line and arc legs (DESIGN [variables.kinds]). Each line leg is an extrude and each arc leg a revolve, built as one body; a corner is a radius-zero pivot. The slot is `heading`. The units are filed from here; Ev agreed this track runs them, with each crossing announced. (PYDOOR orchestrator)
- 2026-12-06 — closed by `node-sweep-evaluates-along-its-path`: a document's sweep reads a `Path` and builds along it, so some document spelling of a sweep evaluates to a body (the corpus document `path_sweeps`, an L and an S). DOORS' `the-viewer-cannot-author-a-sweep` is opened in the same PR, and Python's constructor is `python-authors-a-path-and-a-sweep`. (PYDOOR sweep-eval lane)
