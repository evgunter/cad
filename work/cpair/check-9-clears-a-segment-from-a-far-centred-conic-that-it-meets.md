---
id: check-9-clears-a-segment-from-a-far-centred-conic-that-it-meets
kind: issue
title: Check 9 reads a segment apart from a far-centred conic that comes within the band of it
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Check 9 asks two things of a pair of edges (`validate::spans_meet`): whether they meet, and
where that gives out, whether they are shown apart (`geom_brep::curve_pair::apart_past_ends`).
The second can say that they are apart where the exact distance does not.

Found by the hosted run and the review of #11467 at `a0d4703d5f`, where
`splitting::section_loops::far_clear_rows::a_segment_clears_a_far_centred_conic_only_where_it_is_clear`
asked check 9 in place of the split's own reader. A ten-metre segment beside an ellipse whose
centre stands `far` metres off, the band's zero at 1e-12, seed `0xd0372090c2a105b2`:

| `far` | cleared | wrongly | of those, a touch that the carrier walk drops |
|---|---|---|---|
| 1e4 | 491 | 0 | 0 |
| 1e5 | 532 | 32 | 0 |
| 1e6 | 954 | 129 | 20 |

**By reading, the cause** is `apart::least_way` (`crates/geom-brep/src/curve_pair/apart.rs`).
It reads the way between the two spans' control nets, at the points that the carriers
evaluate to. A conic's point is worked out from its centre, so at `f64` it is off by about
the rounding of a number as large as `far`, and nothing is charged for that. At 1e5 m the
rounding is about 1.5e-11, more than the band's escalation of 1e-11. The nodes are enclosures
of the scalar's bracket, which at `f64` is a point.

**How far it reaches** (the review of #11467). Both readers on the same 2,000 draws at each
size and ε, seed `0xd0372090c2a105b2`: what check 9 clears and the split's reader does not, by
where the line stands exactly.

| ε | 1 m to 1e4 m | 1e5 m | 1e6 m |
|---|---|---|---|
| 1e-12 | 0 | 32 of 445 clear but in the band | 44 of 860 that cross past the band, 26 of 142 that cross in it, 2 of 32 touches, 39 of 141 clear but in the band |
| 1e-9 | 0 | 0 | 2 of 471 clear but in the band |
| 1e-6 | 0 | 0 | 0 |

So no part of ordinary size is reached. At 1e-9 and 1e6 m the rounding is about 2e-10, far less
than the escalation of 1e-8, and it turns only a gap that is already that near to it: this fits
the cause as read. A crossing is passed only where the rounding is as large as the escalation.
One shape was drawn, a ten-metre segment beside an ellipse of ratio 3.

The split's own reader asks the first question alone, and the same row holds of it but for the
one wrong clear in
`work/green/main-red-a-segment-clears-a-far-conic-it-should-not-at-seed-d193f95f.md`.

Who else asks: `census/curved.rs` (`meet_or_apart_unlogged` and its twin), so check 9 and the
census, on main as here.

Until it is mended the split has to keep a reader of its own beside check 9
(`the-split-reads-two-section-loops-ellipse-pairs-twice`).
