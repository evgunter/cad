---
id: a-union-of-two-lofts-refuses-where-their-corners-are-near-and-apart
kind: issue
title: A union of two lofts refuses where a corner of one is near a corner of the other and not at it
status: open
opened: 2026-12-24
priority: P0
---

Two lofts stacked with a corner of one's foot on a side of the other unite
(`crates/sweep/tests/walls_that_share_a_side.rs`,
`a_boss_on_part_of_a_side_unites`), unless that corner is near the other's own
corner. Then the union refuses typed, in both orders. No such pose gave a wrong
body.

## Seen

A square loft of half-widths 1, 1.3, 1, with a second on it slid by `d` along a
side, or a boss whose foot ends `d` short of the corner. By `d`:

| `d` | ε 1e-9 | ε 1e-6 | ε 1e-12 |
|---|---|---|---|
| to 0.3 ε | unites | unites | unites |
| 0.9 ε | refuses | refuses | refuses |
| 5 ε | `Escalated`, `Containment` | the same | the same |
| 1000 ε | crossing, `Floor` | crossing, `Exhausted` | crossing, `Floor` |
| 1e-6 | crossing, `Floor` | in the band | crossing, `Exhausted` |
| 1e-5 | crossing, `Exhausted` | not tried | not tried |
| 1e-3 | boss: crossing, `Exhausted`; slid: unites | crossing, `Exhausted` | not tried |
| 2.4e-3 | unites | crossing, `Exhausted` | unites |
| 0.01 | not tried | unites | not tried |

"Crossing" is `SplineCrossingUnsettled`, from the count of an edge's crossings
with a face, and comes before the interior-loop guard. To ten ε the corners are
in the band, and a refusal is right. Past it they are plainly apart, and up to
about 2e-3 the walk runs out of floor or budget: its reach is a length that does
not follow ε.

The walk's own reason was not traced.
