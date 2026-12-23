---
id: shown-to-cross-halves-a-path-without-end-where-a-familys-value-never-narrows
kind: issue
title: shown_to_cross's where_it_meets halves a path in both halves until its parameters stop halving where a family's value never narrows: exponential calls, and the open decision log runs out of memory
status: closed
opened: 2026-12-20
closed: 2026-12-22
priority: P1
branch: embed/crossing-search-ends
---


## Finding (embed/moving-corner-order-zero, 2026-12-20)

`injective::where_it_meets` (`crates/topo/src/injective.rs`, called by
`shown_to_cross` → `passes`) asks a path's piece whether it is decided
past the band off `psi`'s carrier. A piece that is not decided past the
band is halved, and both halves recurse, unless its value lies within
the band, spans no more than the band, or its parameters no longer
halve. Over a family held as enclosures (a body at `Sym<Interval>`),
the value's width is the family's spread, which halving the path does
not narrow. So the recursion runs to where `f64` stops halving, in
both halves at every level: by estimate, from the 55-frame depth below
and not counted, on the order of `2^50` calls. Each call
decides through the `k_stats` funnel, whose open frame records every
verdict, and the log runs out of memory.

**Measured** on `origin/main` `27fb180960`, gate profile. The reviewer's
notched plate (`round-hole-measure/instrument4.patch`'s
`review_notch_over_a_box.rs`, on `embed/round-hole-notch-measure`):
tip `Down`, `t ∈ [0.5, 0.501]`, extruded at `Sym<Interval>`, asked
`embedded`. It aborts with `memory allocation of 8589934592 bytes
failed` (17179869184 bytes on `embed/moving-corner-order-zero`)
under a 6 to 10 GB cap. The backtrace is 55 frames of `where_it_meets`
under `passes` ← `shown_to_cross` ← `Bound::pair`, allocating in
`k_stats::record_verdict`. Without a cap it takes the box's 15 GB. The
measurement branch (`embed/round-hole-notch-measure`, with the pair
chart and the placement mend merged) read the same body `Budget` in
30 to 34 s, so this path is not reached there or is cut short.

**What a fix needs.** The halving must stop where a halving does not
narrow the value, not only where the parameters stop halving: for
example, keep a piece whole when its halves' values are no narrower
than its own by some fraction, or cap the depth at the walk's
`max_cell_depth`. Either keeps the hull a superset, so no crossing is
told that was not.

**Owed once it clears**: the body-level row of
`injective::corner_on_its_anchor` at `Sym`, a notched or boxed body
whose plane corners are read in parts through `embedded`, which every
such body asked at body level aborts on today. Its fixture-level rows
are `injective::presentation_rows::corner_on_its_edge_rows`.
(2026-12-21: one such body row exists without waiting on this row. The
slotted plate whose floor moves, at `Sym<Interval>`, is `Embedded`
through `embedded` with its corners read off their anchors,
`corner_on_its_edge_rows::a_slot_whose_floor_moves_is_embedded_in_pose_{0,1}`;
a notched or boxed body is still owed.)

**Built with `the-crossing-proofs-search-runs-away-in-memory-over-a-family`** (one function, one runaway); the tier is named there. (EMBED orchestrator, 2026-12-22)

## Closed

Built as `the-crossing-proofs-search-runs-away-in-memory-over-a-family`
says. The owed body row is
`corner_on_its_edge_rows::a_notched_plate_over_a_narrow_family_is_embedded`
(topo, `injective::presentation_rows`): the notched plate at
`Sym<Interval>`, its tip moving down, toward a corner and toward an edge
over `t ∈ [0.5, 0.501]`, is `Embedded` through `embedded`. It is a row of
`corner_on_its_anchor`: its question never reaches this search.
