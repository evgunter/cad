---
id: a-profiles-outline-covers-the-held-edges-it-lies-on
kind: issue
title: A profile's outline is drawn over the held edges it lies on
status: closed
opened: 2026-12-23
priority: P3
cost: E
branch: ux/easy-picks
closed: 2026-12-24
pr: 10254
---


**Finding.** With every edge of an extruded plate held, in the blend tool
or in a fillet's re-pick, the visible edges that the profile lies on are
drawn in the green of a committed outline, and not in the colour of a held
pick. So two of twelve held edges look as if they were not held. The
picture has 635 such green pixels in either tool, and main's blend tool
draws the same.

The outline's lines and the edges' marks are both in
`crates/viewer/src/pane/viewport.rs` (`push_committed` and the held
edges' mark), and the outline comes out on top where the two coincide.

**Wanted.** An edge that is held looks held, whatever else lies on it.

**Reproduce.** `cargo run -p viewer --features app,test-support --example
drive -- <script>`, with this script, and look at the two front bottom
edges:

```text
window 1280 800
settle
click "Add"
click "New profile"
settle
click "m"
click "mm"
settle
click "Add rectangle loop"
settle
click "width = "
type "60"
key Enter
settle
click "height = "
type "40"
key Enter
settle
click "Extrude"
type "30"
key Enter
settle
click "Zoom to fit"
settle
click "Reshape"
click "Blend tool…"
click "Select all edges"
settle
hover "Controls"
settle
picture held.png
```

## Closed (2026-12-24)

PR 10254. A selected or hovered outline has a lane of its own under every mark of an edge.
