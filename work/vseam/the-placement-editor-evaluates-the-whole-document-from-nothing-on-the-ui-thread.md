---
id: the-placement-editor-evaluates-the-whole-document-from-nothing-on-the-ui-thread
kind: issue
title: The placement editor evaluates the whole document from nothing on the UI thread at each draft it judges
status: open
opened: 2026-12-22
priority: P2
cost: E
---

Found by the sweep of `ux/certify-cone` for whole-document evaluations handed no earlier run.

`DocSession::bundle_judged` (`crates/viewer/src/session.rs:6235`) evaluates the drafted document with `evaluate(run.doc(), None, ..)`, inside the frame that asks. It is cached per generation and op, so a still draft costs one evaluation, and every new value a person types or drags costs another. `DocSession::drafted` (`session.rs:5959`) does the same over the committed document.

The session holds the landed evaluation, which differs from the draft in the placement and what reads it. Handing it over as the prior leaves the draft's cost at what the draft changes. The reuse rules are `evaluate`'s own (`PriorRefusal`), so no caller has to decide what is still valid.

**Not measured.** The cost is read off the call sites.

Done when both calls take the landed run as their prior, held by a count of the nodes evaluated (`EvalCounters::nodes_run`).
