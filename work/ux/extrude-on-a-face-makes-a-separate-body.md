---
id: extrude-on-a-face-makes-a-separate-body
kind: issue
title: extruding a profile drawn on a face makes a separate body; joining it is a three-step detour that leaves a hidden node selected
status: open
opened: 2026-12-11
priority: P2
cost: M
---

## Finding

Driven: plate → `New profile on a face…` → top face → circle →
`Extrude`. The boss is its own body; there is no add/join choice on the
extrude. `Combine bodies` → `Boolean tool…` shows "none picked" though
Extrude 2 is selected, so both bodies must be picked in the viewport.
After `Commit boolean` the selection stays on "the end cap of Extrude 2",
now "is not drawn: an operation reads it as a body"; `Union 1` is not
selected and is off the graph strip. Focus lands on `Pattern tool…`.

Design question: whether an extrude on a face of a body offers (or
defaults to) joining that body. Smaller fixes: the Boolean tool seeds its
picks from the selection; a commit selects the node it made.
