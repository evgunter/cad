---
id: a-slabs-two-caps-k-eps-apart-sharing-nothing-spend-the-pair-budget-in-the-distance-walk
kind: issue
title: Two plane faces of a slab Kε thick that share nothing (by the build, its two caps), spend the pair budget in the distance walk once the slab's side strips are read
status: open
opened: 2026-12-13
priority: P1
cost: M
refs: [a-strip-middle-is-read-by-no-presentation-so-two-thin-faces-along-one-edge-spend-the-pair-budget]
---


## Finding

From `embedcorner/strip-middle` (PR 9056), traced 2026-12-13 through the
gate's ask logged and passed (`embedcorner/strip-middle-measure`,
MEASUREMENT ONLY): each touching pair's departure outcome and each
other pair's distance visit tallied by face pair.

`sweep` `review_blend_k_rk_probes::a_tilted_sketch_plane_moves_nothing`
runs `print_rk_probe` on a tilted sketch plane: `rect(2, f·Kε)`
extruded by `u·ε + n·Kε`, a slab `Kε` thick (the file's module docs).
Two of its asks refuse `Budget(Pairs)` on `1v1`/`2v1`, two plane faces
that share nothing. Per ask:
- `1v1`/`2v1`: 64,839 pairs the distance question does not decide,
  and 27,040 it decides apart. The pair is never touching.
- The touching pairs cost little: `1v1`/`3v1` and `2v1`/`3v1` 142 near
  pairs each (93 split at the departure), `1v1`/`5v1` and `2v1`/`5v1`
  277 each (186 split, 88 certified).
- 672 strip-middle cells refuse at the cap's lean, in band.

Before the strip-middle unit the same asks refused `Budget(Pairs)` on
`1v1`/`3v1`: its side strips spent the budget first. Read as strips,
they cost a few hundred pairs, and the walk reaches `1v1`/`2v1`.
Which faces these are was not read by key; a pair of plane faces of
this slab that share nothing is its two caps, `Kε` apart, the band's
own width. Whether they part at
that distance is the band's question, not a presentation's.

## Asked first

Whether a pair of faces sharing nothing and standing the band's width
apart should refuse typed (in band) rather than on the pair budget.
