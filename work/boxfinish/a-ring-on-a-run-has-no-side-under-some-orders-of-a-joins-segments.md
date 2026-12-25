---
id: a-ring-on-a-run-has-no-side-under-some-orders-of-a-joins-segments
kind: issue
title: Some orders of a join's segments still refuse a Boolean: a ring whose every vertex is on the run that divides its face is no lone strut, and nothing says its side
status: closed
closed: 2026-12-25
opened: 2026-12-25
priority: P1
cost: M
---

**Closed** (2026-12-25). A ring with no point off the run goes to the face
that holds the other halves of the segments still to be joined to it
(`ChordJoiner::home_by_partners`, `crates/topo/src/chord_join.rs`). Chain
1860's union with the slab is a row, in every turn of its list both ways
(`a_ring_joined_along_its_face_goes_with_its_partner::a_ring_along_a_run_goes_with_the_segments_still_to_be_joined_to_it`).
Chain 890 of the same generator refused with PR 11156 alone and builds too,
as do the row's two documents: each was one body in 150 drawn orders. Ball
32 was another defect (`a-ring-clear-of-a-run-on-a-ball-reads-no-side-of-it`).

**Found** drawing unions with the segments joined in random orders, after the cure of `a-ring-that-any-but-its-longest-segment-closes-is-refused-by-readings-of-the-closing-chord`: three unions in
5,428 operations on 1,488 documents, each in two drawn orders. With the join's list taken in its own order each of the three builds. **Nearest first, one did not**: the three-wedge document below refuses
`RingHomingAmbiguous` with no drawn order, in each of 50 ways to write it, where the join goes nearest first, and builds in the list's order.

**A document hands in the refusing order.** The list's order is that of the reduction's null pairs, so it follows how the operands are written down. In 1,803 chains of five or six wedges united in turn and then
taken with the slab, and 227 bored tubes against a ball or a seamed rod, the list's own order refuses `RingHomingAmbiguous` 6 times. Nearest first refused 40. Three of the 6 build nearest first; two of them:

- **chain 1860, the lump united with the slab**, 15 segments. The wedges in turn, each profile started at the corner counted in the last column:

| a | b | q₁ | q₂ | x | from |
|---|---|---|---|---|---|
| 45° | 135° | 0.6941 | 0.3152 | 0.625 to 1.5 | 0 |
| 180° | 225° | 0.5081 | 0.6742 | 0.625 to 1.875 | 2 |
| 45° | 90° | 0.3973 | 0.6917 | 0.625 to 0.75 | 1 |
| 0° | 90° | 0.7167 | 0.7161 | 1 to 1.5 | 1 |
| 0° | 45° | 0.5231 | 0.4142 | 1.375 to 2.125 | 1 |
| 315° | 0° | 0.6005 | 0.7170 | 1.625 to 2.125 | 1 |

  Of 150 drawn orders of that union 23 refuse and 127 build one body.
- **ball 32, a unit ball less a bored square tube through it**, for one pair of the two squares' first corners. Nearest first refuses the same document at another pair.

**The document**, at `f64`, default ε: wedges along the line `y = 2, z = 1`, each a triangle from that line to `q₁` at angle `a` and `q₂` at
angle `b`, over a range of `x`:

| a | b | q₁ | q₂ | x |
|---|---|---|---|---|
| 180° | 270° | 0.248 | 0.401 | 0.5 to 1.375 |
| 270° | 315° | 0.775 | 0.520 | 0.125 to 0.375 |
| 315° | 45° | 0.883 | 0.627 | 0 to 1 |
| 0° | 90° | 0.713 | 0.252 | 0.875 to 1.75 |

**The least of them**: three wedges, 8 segments, joined in the order 1, 2, 6, 4, 5, 7, 0, 3:

| a | b | q₁ | q₂ | x |
|---|---|---|---|---|
| 45° | 135° | 0.328 | 0.316 | 1.375 to 1.625 |
| 315° | 0° | 0.415 | 0.850 | 2 to 2.25 |
| 180° | 225° | 0.305 | 0.425 | 1.875 to 2.5 |

In each, the wedges are united in turn, then united with the slab `y` in [-1, 5], `z` in [-0.5, 1], `x` in [-1, 5]. The first one's 14 segments joined in the order
4, 0, 7, 11, 2, 1, 6, 9, 13, 12, 5, 8, 3, 10 of `topo::join_segments_in_order` refuse `RingHomingAmbiguous`. (The lengths are rounded to three
places here, and the document was not rebuilt from them.)

**Read, not traced.** `ChordJoiner::rehome_rings` leaves a ring that lies on the run pending where it is a pierce ring, a lone strut. One
that has already been joined to another strut is no such ring, and refuses.

**Done when** the document builds one body in every order drawn, or the refusal is shown to need an order no list has.
