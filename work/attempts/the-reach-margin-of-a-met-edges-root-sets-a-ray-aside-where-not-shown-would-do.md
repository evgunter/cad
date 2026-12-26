---
id: the-reach-margin-of-a-met-edges-root-sets-a-ray-aside-where-not-shown-would-do
kind: issue
title: the reach margin of a met edge's root sets a ray aside where not shown would do
status: open
opened: 2026-12-24
priority: P2
cost: E
---


## The finding

`edge_gap::shown` reads whether a met edge stands for a root of its
face's carrier (`solid_contain::reaches_root_in_band`). A margin that is
an enclosure across the band's edge sets the whole ray aside, one from
2 ε to 20 ε among them, which no member shows.

It is a one-sided test, settled by reading its one consumer
(`ray_crossings`). "Not shown" leaves the root to no edge, and the ray
reads nothing where its count reaches it, which holds whatever the truth.
So an enclosure across the band's edge can read "not shown" too, and the
ray is lost only if its count gets there.

## The fix

Read it through `k_stats::one_sided`. A ray that stops on a mark so left
has to rest on the reading, or its claim to have met nothing undecided is
false (`k_stats::AttemptEnd::Unread`).
