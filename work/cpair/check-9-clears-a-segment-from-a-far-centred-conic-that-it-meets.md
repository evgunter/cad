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
of the scalar's bracket, which at `f64` is a point. If that is all, it shows at a band of 1e-9
from about 1e8 m. Not measured there.

The split's own reader asks the first question alone, and the same row holds of it but for the
one wrong clear in
`work/green/main-red-a-segment-clears-a-far-conic-it-should-not-at-seed-d193f95f.md`.

Who else asks: `census/curved.rs` (`meet_or_apart_unlogged` and its twin), so check 9 and the
census, on main as here.

Until it is mended the split has to keep a reader of its own beside check 9
(`the-split-reads-two-section-loops-ellipse-pairs-twice`).
