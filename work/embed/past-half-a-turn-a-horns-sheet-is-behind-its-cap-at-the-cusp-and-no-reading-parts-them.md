---
id: past-half-a-turn-a-horns-sheet-is-behind-its-cap-at-the-cusp-and-no-reading-parts-them
kind: issue
title: A horn's lune turned past π refuses: its sheet comes round behind each cap, within ε of it near the cusp, and the cap's plane has it on both sides
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-horns-cusp-is-a-zero-angle-apex-no-certificate-parts]
---

## Finding

Found by EMBEDGATE's horn-cusp unit (2026-12-23). A horn's sheet stands
off a cap's plane by `ρ(v)·sin(u − u₀)`, `u₀` the cap's meridian. In a
lune turned past `π` the sheet holds `u₀ ± π`, where that changes sign:
it is behind the cap, on the far side of the axis. The cap is on
`ρ ≥ 0` at `u₀`, and so meets the sheet there only at the cusp. Near the
cusp both are within `z²/2r` of the axis, so at `ε = 1e-9` and `r = 1`
cells up to about `4.5e-5` along the axis are within ε of each other and
clear by value of no separator, though they do not hold the cusp.

At turns 3.6 and 5, each cap against the sheet refuses `Uncertified`,
`Departure`, on their shared meridian (the needles from above and below,
the needle through 1.2, the horn's circle; asked alone at 4,096 cell
pairs). Pinned refused, never told it crosses:
`sweep::all the_football_revolves::a_sheet_past_half_a_turn_from_its_cap_is_uncertified_at_the_cusp`.

**Which test needs it.** None but that row: no other test in
`the_football_revolves` turns a horn's cusp past `π`. Its part-way turns
are 2.

## What would read it

A plane through the axis square to the cap's: the cap is on `ρ ≥ 0` of it
and the sheet near `u₀ ± π` on the other side, each zero on it only at
the cusp. The cap leaves it at second order, its edge being tangent to
the axis there. The cells near the cusp that do not hold it need it too,
read as a plane through a vertex they are near without holding.
