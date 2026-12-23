# GRAPH leaves the tracker — 2026-12-23

GRAPH (a graph view of the document's dependency DAG) opened 2026-12-03,
cut out of CHROME. Its plan's one exit criterion was that the viewer
draws the dependency DAG the design settles on, in the home it settles
on, and that the row asking for it is closed: the recipe graph is the
viewer's only node surface (`crates/viewer/GUI-DESIGN.md` G6), and
`the-viewer-has-no-graph-view-of-the-document` is closed. Ev ruled on
2026-12-23, in chat, that it needs no exit walk.

## Where the open rows went

| row | where |
|---|---|
| `the-windmill-story-reads-a-space-row-as-a-fault` | done in the closing PR |
| `rename-tree-to-nodes` | done in the closing PR |
| `the-graph-pane-starts-as-a-sliver` | `work/ux/`, which already named it as the home of the graph's legibility |
| `a-long-solid-arrow-from-a-chains-base-bends-the-chain` | `work/ux/` |
| `space-reads-drawn-as-their-own-arrow-class` (still parked) | `work/ux/` |
| `graph-node-thumbnails` | `work/ux/` |

The moved rows went by `git mv`, ids and bodies otherwise unchanged.
Its one claimed path, now `crates/viewer/src/nodes.rs`, is claimed by
UX and CHROME.

Recover the program, plan and log files and the closed rows at
`bee7a05b6e1a2c0af9662fca1d9fbf975b7fb45b`:

    git show bee7a05b6e1a2c0af9662fca1d9fbf975b7fb45b:work/graph/<FILE>
