---
id: material-read-back-walks-hops-into-tool-keys
kind: issue
title: Through::images walks the hop map past a tool key, looking a tool-arena key up in a material-keyed map
status: open
opened: 2026-12-19
priority: P3
cost: E
---


## What

`Through::hops` (`crates/topo/src/boolean/material.rs:205-207`) maps an
edge the union minted to the edge it was split from, "in the
material's keys or, where that is one of the tool's, the tool's":
`Through::new` writes `edges.get(&parent).copied().unwrap_or(parent)`
(~`material.rs:457`), and `absorb` writes `keys.edge(up).unwrap_or(up)`
(~`material.rs:638-640`), so a value is a tool key wherever the parent
is one of the tool's edges.

`Through::images` (`Cell::Edge`, ~`material.rs:785`) walks that map
from a material key until a key has no entry. Once a hop lands on a
tool key, the next step looks that tool-arena key up in a map keyed by
the material's arena. Where the two arenas share a key value, the walk
reads on through an unrelated material edge's hop, and the
`seam_faces`, `seam_edges` and `edge` reads after it take the wrong
key; a cycle closed that way now panics with a message that says the
hops are SplitEdge records which never cycle, which is not what went
wrong.

Whether the arenas can share such a value was not settled when this
was filed (found reviewing PR 9601; the old unbounded `while let`
had the same lookup and would have hung where the walk now panics).

## The fix

Stop the walk at a tool key: walk the material's own hops (`stop` at a
key `edges` maps, or keep the hop's material parent and translate the
root once), so no tool key is looked up in a material-keyed map.
