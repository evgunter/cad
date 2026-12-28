---
id: a-line-a-deck-moved-is-wrapped-back-to-its-cell-through-two-roundings-of-a-turn
kind: issue
title: A coordinate line the lift moved a turn, and a range ending at it, are read at a cell a turn back through two roundings of τ, so at the touch's bound to the ulp
status: open
opened: 2026-12-05
priority: P3
cost: M
---

## Finding

Found by `embedchart/clip-end-k` (designer B's ask in
`briefs/fix-clip-end-k.md`), measured on
`embedchart/clip-end-k-measure` (`PROBE_DECK`).

The bore wall of `a_wedge_through_a_collar_holds_beside_the_seam_in_every_pose`
at `Interval` (as built and turned): its seam rulings `7v3` and `37v1`
store the phase `[−2e-323, 2e-323]` and the loop's lift moves them a turn
(`Deck { u: 1 }`), so their image holds `u = [6.283185307179585,
6.283185307179588]`, the stored value plus `τ`'s enclosure
(`crates/topo/src/pcurves/lift.rs`, `Lift::read`; `Lift::corner` reads
that held value, the stored one moved once). The certificate then reads
the line, and since `embedchart/clip-end-k` the floor arc's range ending
at it, at a cell near `u = 0` by moving it a turn back
(`crates/topo/src/injective.rs`, `wrap`, `copies_near`, `turns`):
`[−1.7763568394002505e-15, 1.7763568394002505e-15]`, whose far bound is
[`few_ulps`]`(0)` to the ulp. The touch (`within_touch`) and the reach
(`meets`) read that one value against that one bound, so they agree
(pinned by `injective::corner_reach_rows`), but both sit on the bound:
read on its stored branch and moved by its whole turns once relative to
the cell (`0` turns here), the line would be `[−2e-323, 2e-323]`.

Since ONEROUND's corner readings (2026-12-24) neither reader holds that bound:
`within_touch`, `meets` and the row that pinned them are gone, and a line or
an end is met by its enclosure's own bounds. The enclosure is still the line
moved a turn and back, twice as wide as moved once.

## What a fix needs

The line's place in a cell (`Iso::at`, `placed_line`) and a range's
copies (`copies_near`) read from the stored value and the deck's turns
plus the cell's, one move. That changes where every lifted line on a
periodic axis is read, the touch included, which EMBED, EMBEDCORNER and
EMBEDSMOOTH read too: a contract change for `Use`/`Iso`, wanting the
census door and the tour walk before and after. Not a refusal today.
