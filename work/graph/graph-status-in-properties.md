---
id: graph-status-in-properties
kind: unit
title: graph: a node's status section in Properties, the one place a failure is said in words
status: open
opened: 2026-12-05
priority: P1
cost: M
parent: the-viewer-has-no-graph-view-of-the-document
refs: [8380]
---


Design: PR 8380 (G6). Ev chose Properties over a popover on the box
(round 2: "(a) works").

A node's status section at the top of Properties: failure words,
carried refusals, site lines (`marks::say_unlit`), the repair link, the
"downstream of X" pointer, offered fixes (accept a part version, add to
product), an instance's part-version standing, a measure's full
comparison. The toolbar's failed badge and `Follow` land there; the G4
census rows re-point to it.
