---
id: a-corner-under-a-graph-separator-is-read-at-its-vertex-by-value-alone
kind: issue
title: A corner under a graph separator is read at its listed vertex by its value alone, so a slide along the graph is not read
status: open
opened: 2026-12-23
priority: P2
cost: M
---


## Finding

PR 10100 (on main) makes `injective::sign_on` read a corner at a listed vertex by two distances, each within ε: its part across the separator, and its slide along its own face off the vertex. The second is asked only under a plane anchored at the vertex (`Psi::Anchored`, `Anchor::At`). Under the graph separator a corner is still read by value alone (`Psi::corner_value`).

**Can a slide hide there?** Read from the code, not run: yes, for a hand-built pair. The value is taken off a root, the carrier's point at the vertex's end parameter, across the graph's slope bound. A corner slid along the graph's columns changes the value by at most the slide times that slope, so where the graph runs nearly level a slide past ε is not seen.

**What holds it on a finished body.** Tier 3's end pins: each edge's end is decided within ε of its vertex, the whole distance, before the question is asked. So a finished body's corner is within about 1.41ε of its vertex under this separator too, and no finished body is known to be certified wrongly by it.

## What a fix needs

The vertex's stored point in the graph's arm of `sign_on`, which holds none today, and then the same reading (`Presented::slid_from`, or the end pin the corner carries). First a row: a pair parted by a graph at a vertex shared alone, one face slid 1.2ε along the graph, which must refuse.
