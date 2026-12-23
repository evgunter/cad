---
id: the-viewer-selects-one-thing-at-a-time
kind: issue
title: The viewer selects one thing at a time
status: open
opened: 2026-12-23
priority: P3
cost: H
refs: [pick-priority-filter-vocabulary]
---

## What

Disclosed at `crates/viewer/GUI-DESIGN.md:201`. `Selection`
(`crates/viewer/src/session/select.rs:389`) holds one thing, so a verb
over several edges or bodies collects them in its own tool. The filters
are `pick-priority-filter-vocabulary`.

Nobody is known to need it yet, which is why this ranks below P1.

## Done when

Several things can be selected at once, and a verb that takes several
reads them.
