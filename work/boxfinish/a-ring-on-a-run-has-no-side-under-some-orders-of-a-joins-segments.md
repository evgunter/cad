---
id: a-ring-on-a-run-has-no-side-under-some-orders-of-a-joins-segments
kind: issue
title: One order of a join's segments still refuses a union: a ring whose every vertex is on the run that divides its face is no lone strut, and nothing says its side
status: open
opened: 2026-12-25
priority: P2
cost: M
---

**Found** drawing unions with the segments joined in random orders, after the cure of `a-ring-that-any-but-its-longest-segment-closes-is-refused-by-readings-of-the-closing-chord`: one case in about 3,650 unions,
differences and intersections of 995 documents, each in two drawn orders. **In its list's own order it builds.** So no user's document is known to refuse for it.

**The document**, at `f64`, default ε: wedges along the line `y = 2, z = 1`, each a triangle from that line to `q₁` at angle `a` and `q₂` at
angle `b`, over a range of `x`:

| a | b | q₁ | q₂ | x |
|---|---|---|---|---|
| 180° | 270° | 0.248 | 0.401 | 0.5 to 1.375 |
| 270° | 315° | 0.775 | 0.520 | 0.125 to 0.375 |
| 315° | 45° | 0.883 | 0.627 | 0 to 1 |
| 0° | 90° | 0.713 | 0.252 | 0.875 to 1.75 |

United in turn, then united with the slab `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5]. The 14 segments joined in the order
4, 0, 7, 11, 2, 1, 6, 9, 13, 12, 5, 8, 3, 10 of `topo::join_segments_in_order` refuse `RingHomingAmbiguous`. (The lengths are rounded to three
places here, and the document was not rebuilt from them.)

**Read, not traced.** `ChordJoiner::rehome_rings` leaves a ring that lies on the run pending where it is a pierce ring, a lone strut. One
that has already been joined to another strut is no such ring, and refuses.

**Done when** the document builds one body in every order drawn, or the refusal is shown to need an order no list has.
