---
id: release-asks-the-same-places-of-a-face-with-traced-edges-again
kind: issue
title: releases_along asks whether the same places are inside a face with traced edges again for each face beside it, a tenth of a second each
status: open
opened: 2026-12-27
priority: P2
cost: M
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::releases_along` (`crates/topo/src/release.rs`) takes 12 s a way,
and 28 s where its tori are read, on a part of 14 faces: a turned part
bored by another whose axis is a little askew, so that tori meet cones and
tori in traced curves (at opt-level 1; about 7 s and 20 s in an optimised
build). The part is draw 20 of kind 4 at `SEED=21` in
`review_rounds_probes.rs`, on the branch `newverbs/review-rounds-probes`,
and is undecided either way.

One face has nearly all of it. Whether a place is inside that face takes a
tenth of a second (`Below::holds`, `crates/topo/src/lean.rs`: a walk of a
ray across its boundary, against traced curves), and of the places sought
none is decided inside.

- **Its lean asks them first**: `Below::run`, for the bound from below. That
  is 11.7 s of the 12.
- **Then each pair asks them again.** `Scene::rim_depth` seeks a place deep
  in the hull of the one shadow, 43 to 53 places at a time and 5 to 6 s for
  each face that the slow one is read against. A torus that is entered once
  is one of those, and one that was not read cost nothing here.

How near its edges a place is costs next to nothing, but asking that first
spares none of these.

## Owed

The places of a face decided once and kept, before any pair asks: what one
pair decides is no record of a later one's (`Scene::make_ready`), so they
cannot be kept from the first pair that asks. Or a walk that settles a
place beside a traced curve for less.
