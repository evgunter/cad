---
id: graph-node-thumbnails
kind: unit
title: graph: thumbnails on the boxes (profile outlines; body stills off the UI thread)
status: open
opened: 2026-12-05
priority: P2
cost: H
refs: [8380, the-viewer-has-no-graph-view-of-the-document]
---


Ev, PR 8380 round 2: thumbnails are a follow-up, not this sitting's
work. G6 says a box shows "by a picture of it" where its value has a
shape. Design from the PR 8380 designer report:

- **Profiles** draw their outline as line art straight from the
  evaluated loops, with no render step (about E–M).
- **Body-valued nodes** get a small flat-shaded still of the node's own
  value (about H):
  - a fourth worker over the `evalseam` submit/poll vocabulary does the
    work: a coarse tessellation scaled to the body, then a software
    drawing into an atlas;
  - the cache is keyed by the node's content key, its colour override
    and the theme's body colour, and an image is either current or
    absent, never stale;
  - it tessellates intermediate bodies the scene never draws, which may
    take seconds on a dense document, so it must never block.
- **Measures and assertions** show no picture: their readout on the box
  stands in.

Measure the tessellation cost on the dense corpus document first.
