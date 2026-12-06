---
id: graph
kind: program
title: GRAPH — a graph view of the document's dependency DAG
status: active
opened: 2026-12-03
group: gui/viewer
prefix: graph/
tag: (GRAPH orchestrator)
paths: [crates/viewer/src/tree.rs]
keep_out: [cut out of CHROME on 2026-12-03 by the CHROME orchestrator because its one row is program-sized (X, 40 points) and put CHROME at 65 of 30, the rest of crates/viewer is CHROME's and a unit here that edits the feature tree or the panes announces the seam on work/chrome/log.md, the dependency data is editor-core's (doc.upstream) and is read not edited]
budget: 40
---

**A graph view of the document.** Ev suggested it (in chat,
2026-11-22): "this would be a bigger project, but a graph display for
the parts?". The viewer draws the document as a flat feature tree and
has no view of the DAG it is a recipe for.

The track holds one row, an extra-hard P1: design it, then build it.
Its `budget` is 40 because that one row is priced at 40 points, a
placeholder until the design settles; it was cut out of CHROME
(`work/chrome/log.md`, 2026-12-03) because it alone carried CHROME over
its 30.

Plan: `work/graph/plan.md`. Log: `work/graph/log.md`. Lanes are held to
`docs/prompts/implementer-discipline.md`,
`docs/prompts/reviewer-style-lane.md` and `docs/prompts/designer.md`,
handed over by path.
