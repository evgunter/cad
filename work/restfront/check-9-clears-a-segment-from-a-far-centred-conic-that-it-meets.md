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

By reading, the cause is the second question, since the split's reader asks the first alone and
the same row holds of it but for the one wrong clear in
`work/green/main-red-a-segment-clears-a-far-conic-it-should-not-at-seed-d193f95f.md`. Not
measured: a nearer centre, and the band at 1e-9 and 1e-6.

Until it is mended the split has to keep a reader of its own beside check 9
(`the-split-reads-two-section-loops-ellipse-pairs-twice`).
