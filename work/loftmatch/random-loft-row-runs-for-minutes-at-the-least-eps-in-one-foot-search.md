---
id: random-loft-row-runs-for-minutes-at-the-least-eps-in-one-foot-search
kind: issue
title: The random loft row runs for over eight minutes at the least ε on two seeds, inside the search for a point's foot on a wall
status: closed
opened: 2026-12-26
closed: 2026-12-29
pr: 12204
priority: P2
---

Met by ATTEMPTS on main at `9b05102b77e`, 2026-12-26, while reading
`work/green/main-red-ten-slow-sweep-rows-no-row-holds-at-977a256b55.md`.

`sweep`'s `a_corner_walls_slices_stay_simple::a_random_loft_that_builds_holds_its_slices_volume`,
CI's build settings, run alone or nearly:

| seed | ε = 1e-9 | 1e-6 | 1.37e-12 |
|---|---|---|---|
| `0x3825bce9da701e15` | 15.7 s | 6.4 s | 509 s, passes |
| `0xf62b62ed7170a7f9` | not run | 7.6 s | stopped at 500 s |

The nightly of 2026-12-25 (head `977a256b551`) ran the row in 30 s at the least
ε, on a seed of its own.

**Where the time goes.** Stacks taken about six minutes into the first seed's
run, several over about a minute, stand in one place each time: the finish of a
loft's body mints a pcurve, `nurbs_iso_derive`
(`crates/topo/src/pcurves/mint.rs:1493`, by its closure at `:1429`) asks
`derive_chart_foot`, and that is in `NurbsSurface::invert_within`
(`crates/geom/src/surfaces/inversion.rs:562`), halving cells of the wall. The
search is bounded by `INVERT_MAX_CELLS` (`1 << 16`) for each call. Whether one
call runs to that bound, or many calls do, was not measured.

**Since when is not known.** The first seed's draw has thirteen lofts that
refused as `NotFinished` at 1e-9 on main at `e5036646f6d`, and none on
`9b05102b77e`. So some lofts reach the finish now that did not, and PR 10888,
which merged between the two, is the first to look at. The least ε was not run
on the older main.

Done when the row runs at the least ε in about the time that it takes at the
default, or a line here says why the search has to be that long.

`CAD_FUZZ_SEED=0x3825bce9da701e15 CAD_TOLERANCE_EPS=1.37e-12 cargo nextest run --profile ci -p sweep --ignore-default-filter -E 'test(a_random_loft_that_builds_holds_its_slices_volume)'`

## The plainest body that shows it (2026-12-26, DEMOS)

One wrapped loft between a square and a circle, built alone by `loft_body` at
v-degree 1 (demos/tour's `ci-tour` profile, other lanes building beside it).
A square to a square, and a circle to a circle of the same or another radius,
took under 0.1 s at every ε here, so it is the walls that come to a corner.

| square, radius, height | ε = 1e-9 | 1e-11 | 1.37e-12 |
|---|---|---|---|
| 0.4 m, 0.15 m, 0.3 m | 0.27 s | 3.1 s | 20.9 s |
| 4 m, 1.5 m, 3 m | 0.55 s | 21.9 s | 32.6 s |

Six stacks over 36 s of the hollow body's build stood in the same search, by
two callers: `part_at_changes` reading each edge's image
(`topo::edge_wedge::held_image`), and then the finish's `complete_pcurves`.

It is why the tour's `duct_adapter` runs its shell probe in the suite and not
in the walk.

## Closed (2026-12-29)

On main at `1d9d98c7692` the row at its first seed takes about 5 s at both ε
(4.8 s at 1e-9, 4.5 s at 1.37e-12, opt 0), and `NurbsSurface::invert_within` is
called by none of its lofts, nor by the wrapped square to a circle at 0.4 m or
4 m, at 1e-9, 1e-11 or 1.37e-12. So the search is gone from both bodies, and
there is nothing to count. Which of the changes since 2026-12-26 took it away
was not looked for, nor whether PR 10888 had doubled it. The second seed was
not run.

The row stays in the slow set, since 5 s is past the bar.
