---
id: a-pair-near-two-shared-edges-is-asked-twice-more-where-neither-reading-can-part-it
kind: issue
title: A pair near two shared edges that nothing parts is asked near each alone though neither can part it, and the one-face ring's row runs a quarter slower
status: open
opened: 2026-12-24
priority: P2
cost: M
---


## Finding

`injective::parted_at_one_edge` asks a pair near exactly two shared edges, where
nothing parts it near both, again near each edge alone. Where neither reading
parts it, both are spent for nothing.

`the_fat_one_face_ring_holds_its_corner_bars_at_its_vertex_in_every_pose`
(slow set) shows it. Its plane and its torus share two arcs that join at one
vertex. In PR 10264's review the row called the function 17,036 times and no call
certified, and the row ran 22 to 28 % slower: 188 s of CPU without the
readings and 241 s with them in one local run at CI's optimisation level.

## What would fix it

A test that says from what the pair is near that neither reading can part it,
cheaper than the readings. It has to be sound only in cost: a pair wrongly
skipped is refused, never certified. The half rod's corner and the strip have
to pass it still (`two_edges_of_a_corner_rows`, `two_shared_sides_rows`).
