---
id: a-ray-asks-the-gap-of-an-edge-its-start-or-its-span-then-drops
kind: issue
title: a ray asks the gap of an edge that its start or its span then drops
status: parked
opened: 2026-12-24
priority: P1
cost: E
blocked_on: [a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past]
---


## The finding

`solid_contain::edge_meets` asks each crossed line edge's gap first, and
drops the edge afterwards where the ray's start lies past it or the lines
come closest past its end. A gap that straddles K·ε is logged and then
dropped with the edge, so an answering ray keeps an escalation of a
reading that its answer never used, and the leaf bisects. Never a wrong
certificate.

## Measured (2026-12-24, the band-reading lane, PR 10504)

Escalations beside an answer of the reader door, over four of
`editor-core`'s driven documents (the pocketed cut, the tilted cut at its
narrow widths and where it reaches the subtract, and the cut whose ray
passes an edge in band), counting the attempts that answered over one:

| the order | attempts | what they held |
|---|---|---|
| the gap first (the tree) | 96 | `Edge` 102, `Advance` 24, `EdgeSpan` 12 |
| the two filters first, as they log today | 356 | `EdgeSpan` 675, `Advance` 44 |
| the two filters first, read off the record | 0 | |

The gaps are enclosures such as `[0, 0.35]`: a box's edge that the ray
passes nowhere near its span. The filters first and logged is worse than
the tree, since every crossed edge is then asked where it is passed: the
cut whose ray passes an edge in band, which certifies in one leaf, runs
out of its budget.

## The fix

Read the span and the start through the one-sided door
(`k_stats::aside`, the blocker's), and ask the gap after them. The third
row dropped those readings outright, and in the last two rows a test
stopped at its first moved pin, so they count what ran before it. Where the ray is marked a graze on
an undecided one, the reading rests, so the count is a lower bound on
what stays.

`edge_gap::start` is read by `curved_edges::fold` too.

**Beside it, `edge_gap::shown` is a one-sided test** (settled by reading
its one consumer, `ray_crossings`' `reaches_root_in_band`). "Not shown"
leaves the root to no edge, and the ray reads nothing where its count
reaches it, which holds whatever the truth. So a margin across the
band's edge need not set the whole ray aside, as it does today, and one
from 2 ε to 20 ε, which no member shows, is "not shown". It wants no cut
at ε in `k_stats::decide_past`. A ray that stops on a mark so left has
to rest on the reading, or its claim to have met nothing undecided is
false (`k_stats::AttemptEnd::Unread`).
