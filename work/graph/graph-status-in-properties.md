---
id: graph-status-in-properties
kind: unit
title: graph: a node's status section in Properties, the one place a failure is said in words
status: dispatched
opened: 2026-12-05
priority: P1
cost: M
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
branch: graph/status-in-properties
---


Design: PR 8380 (G6). Ev chose Properties over a popover on the box
(round 2: "(a) works").

A node's status section at the top of Properties: failure words,
carried refusals, site lines (`marks::say_unlit`), the repair link, the
"downstream of X" pointer, offered fixes (accept a part version, add to
product), an instance's part-version standing, a measure's full
comparison. The toolbar's failed badge and `Follow` land there; the G4
census rows re-point to it.

**Ordering with the tree (orchestrator, at dispatch).** This lands
before the Features pane is retired, and G4 says a failure is put into
words once. So this unit MOVES the words, it does not copy them: the
tree row keeps its status tone and its "repair"/"downstream of"
pointers (which now lead to the node's Properties status), and stops
drawing the failure text itself. Review: single (FULL), Opus 5.5 — the
G4 census rows re-pointing is the correctness at risk.
