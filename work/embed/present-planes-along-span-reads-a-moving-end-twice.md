---
id: present-planes-along-span-reads-a-moving-end-twice
kind: issue
title: present_plane's along span reads an edge's moving end in both its coordinate and its length, so a cell near the fixed end is not placed inside over a box
status: open
opened: 2026-12-20
priority: P2
refs: [a-body-over-a-document-box-spends-the-pair-budget-at-its-plane-corners]
---


Found by `embed/docbox-pair-chart` (2026-12-20), writing its rows.

`present_plane`'s `along` (`crates/topo/src/injective.rs`) places a
cell inside a line edge by `inside = min(x·len, (1 − x)·len)`, with
`x = (c − p)·a / len²`, `a = q − p` and `len = |a|`. Over a box, an end
`p` that moves enters `x` and `len` both, so `(1 − x)·len`, the reach
to the far end `q`, is as wide as `x` makes it. On the square-capped
brick over `1 ± 0.1`, with the ends read at the pair (`p` the moving
end, `v ∈ [−1.1, −0.9]`, `q` fixed at `0`), a cell a quarter of the way
from `q` (`v = −0.25`, inside the edge by `0.25` at every member) reads
`x ∈ [0.48, 1.15]`, and the span is not decided past the band.
`(q − c)·a / len`, the same quantity, reads `[0.2, 0.3]`.

Not changed in that unit: the form changes `along`'s enclosures at
`f64` too, which that unit holds to today's bit for bit. Whether to
re-spell it (at every scalar, or only where an end's chart reading is
read at the pair) is open. The cell at the edge's middle decides
either way (`pair_chart_rows::a_cell_between_a_moving_ends_members_is_never_read_inside_the_edge`).
