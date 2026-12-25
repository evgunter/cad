---
id: a-selection-loses-its-mark-for-a-frame-at-each-landing
kind: issue
title: A selected face loses its highlight for a frame each time a result lands
status: open
opened: 2026-12-25
priority: P2
cost: M
refs: [a-cheap-result-waits-for-the-slow-one-beside-it]
---


## What a person sees

Between the frame in which a result lands and the one in which its index is there, the picture has
no marks: a selected or hovered face is drawn plain, a drawn edge that is selected is not lit, and a
click is refused as still being indexed. That is one frame where the index is quick, and as long as
the tessellation where it is not. An edit did this once; now that a run lands as far as it has got,
it does so at each landing. Read from the code, not measured.

## Where it is

`crates/viewer/src/pane/viewport.rs`: `frame_marks` returns nothing where `drawn_index` has no index
for the landed run. `crates/viewer/src/pickcache.rs`, `PickCache::index`, is `None` from the asking
to the answer.

## What would help

The marks of the picture read against the run that it is of, until the next index is there. The
captions do so (`ViewerBehavior::pictured`). A pick is another matter: that one is refused about
geometry that the screen does not show is Ev's ruling of 2026-09-15, stated at `drawn_index`.
