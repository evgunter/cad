---
id: the-graph-pane-starts-as-a-sliver
kind: issue
title: The recipe graph's tile is capped at 0.14 of the stack, so the document's main view opens as a sliver above Properties
status: open
opened: 2026-12-06
priority: P2
cost: E
refs: [8538]
---


Filed by the GRAPH orchestrator, from PR 8538's fix pass. To give
Properties back the room its editors had at 1280×800, the graph's
fitted share is capped at `GRAPH_SHARE_CAP = 0.14`. That is about what
a four-row tree took. Since the graph is now the only node surface,
it opens at about 100 pt tall and Fit zooms it until it is hard to
read. The user can drag the divider.

Weigh a layout that gives both panes room, for example:
- the graph beside Properties rather than above it;
- a larger cap, with Properties' editors scrolling;
- a tab.

Decide against what a person sees at 1280×800. If it changes the dock
design it is a GUI-DESIGN question for Ev.
