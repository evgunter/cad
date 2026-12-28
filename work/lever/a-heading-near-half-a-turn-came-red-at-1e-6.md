---
id: a-heading-near-half-a-turn-came-red-at-1e-6
kind: issue
title: At ε 1e-6 a heading near half a turn refuses its leg as one that starts where it ends, red since the row came (PR 11210)
status: open
opened: 2026-12-28
priority: P2
---

`editor-core::all review_11210_a_written_coordinates_place::a_heading_near_half_a_turn_places_its_leg`
is red at ε 1e-6 on the merge that added it, **LEVER's PR 11210**
(`45947713a43`, `lever/plane-misses`), run alone (GREEN, lane A, round 13),
and on main `8f146354bcb`:

    179.99999992460909 deg over 1 m: profile loop 0 refused at step 2: this leg
    runs to y = 1.3158196901240508e-9 m, and starts there already. Recourse: write
    another coordinate, or the leg's end as a point

So it has never been green on main at 1e-6; the 12-27 nightly was its first
run there. At the default ε and the least it passes. The leg runs 1 m, so a
refusal that it "starts there already" reads its y alone, which is the
heading's rounding; whether the row or the refusal is wrong is not weighed.

GREEN pins the row at that stop at 1e-6
(`work/green/main-red-seventeen-nightly-rows-no-row-holds-at-654cfd53fa.md`).

**Done when** the leg is placed at 1e-6, or the refusal is shown right and
the row says so, and the pin comes out.

**Band.** P2: a refusal at one ε of a written coordinate near half a turn.
