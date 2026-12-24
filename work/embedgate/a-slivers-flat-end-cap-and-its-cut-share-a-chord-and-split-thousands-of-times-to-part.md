---
id: a-slivers-flat-end-cap-and-its-cut-share-a-chord-and-split-thousands-of-times-to-part
kind: issue
title: A sliver's flat end cap and its cut share a chord, and split thousands of times to part
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

The unit drum, `z` from 0 to 1, cut by a plane that leans `ψ` off its wall
(`what_a_cut_a_hair_off_a_drums_wall_takes_off_is_embedded` in
`crates/sweep/tests/a_sliver_between_shared_edges_is_embedded.rs` builds it).
The sliver taken off has three faces. Its embedding is certified, and nearly
every split goes to the flat end cap, a segment of the drum's top, against the
cut. Both are planes, close to square to each other, sharing the segment's
chord.

Splits, each pair asked alone, `f64`, default ε, ψ 1e-5:

| place (φ, offset) | pose | cap against cut | wall against cap | wall against cut |
|---|---|---|---|---|
| 0, 0 | as built | 4,764 | 8 | 0 |
| 0, 0 | turned | 6,406 | 8 | 0 |
| 0.4, 0.3 | as built | 6,731 | 8 | 0 |
| 0.4, 0.3 | turned | 10,122 | 8 | 0 |
| 2.2, 0.1 | as built | 4,618 | 8 | 0 |
| 2.2, 0.1 | turned | 7,663 | 8 | 0 |

The whole budget is 65,536 pairs, so a thinner sliver may spend it. That is
not measured.

Not traced: which reading leaves the pair open. The segment is 1e-5 deep, about
9e-3 along its chord, and its arc runs within the chord's reach from end to
end, so a cell sheds the arc only once it is about as short as the segment is
deep.
