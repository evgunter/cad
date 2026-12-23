---
id: limb-twos-memo-key-is-rendered-as-text-on-every-call
kind: issue
title: Limb 2's memo key is rendered as text on every call, before the first reading that usually makes the memo unneeded
status: open
opened: 2026-12-22
priority: P2
cost: M
---


## The finding

`limb2_memo::Key` (`crates/geom-brep/src/pcurve_cache.rs`) is the carrier,
the surface, the window and the band rendered through `format!`, every
number as text. `limb2_offset_sup` builds it, and a second rendering of it
with the parts, before it takes the first reading (`limb2_quick`, or the
closed form's) that usually decides the limb with no memo read at all;
`limb2_quick` renders the same carrier and surface again for its own key.
Rendering is 16.9M of the 150M instructions of twenty `extrude` iterations
at `3cee88e` (11%).

## What a fix is

The key as words, the way `span_memo`'s key beside it already is: each list
behind its length and each variant behind its tag, each scalar as its
certified bracket's two ends' bits, beside the witness kind. It is still the
whole input, compared whole, so no hash stands for it and no collision can
return another input's round. And it is built once, where a memo is first
read, not on the path that reads none. Every input that had a key of its own
keeps one of its own: two inputs share a key after the change exactly where
they shared one before, or where every number the round reads is the same.

Measured with `tools/scn/count.sh` on the branch `analysis/speed/daily`.
