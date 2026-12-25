---
id: the-torus-near-misses-whole-ball-runs-out-of-section-cells-since-pr-10833
kind: issue
title: Since PR 10833, torus_touch_off_faces' whole ball 100ε into the donut refuses GermSectionUnbuilt on a spent section search, where the row holds FallbackExtentUnsupported
status: open
opened: 2026-12-25
priority: P2
---


Filed by GREEN's lane A (round 8). PR 10833 (`bd226976fc2`, "a geom-brep
search that stops says whether it met its floor or its cap") moved this row.

## Measured

`sweep`'s `torus_touch_off_faces::near_misses_answer_by_the_closed_form_distance`
(`crates/sweep/tests/torus_touch_off_faces.rs:559`) is red on main at the
default ε and the least ε, and green at 1e-6. The whole ball sunk `100ε` into
the donut refuses its union with

> whole ball, δ = -1.0000000000000001e-7 Union A·B: got GermSectionUnbuilt {
> a_kind: Torus, b_kind: Sphere, why: Refused(Spent(RanOut { .. cap: Cap {
> of: Counted { name: "section_search_cells", .. }, size: 200000 } .. })) }

where the row holds every refusal of a crossed pose to
`FallbackExtentUnsupported`. Bisected locally over first-parent merges from
the 12-24 nightly's `b5f71c32d3` (green): green at `bb9e448c2a8` (the merge
just before), red at `bd226976fc2` (PR 10833). PR 10833's body says that a
spent sweep is now `GapRefusal::Spent` and that "`GermSectionUnbuilt` stands
unsettled", so the type of the refusal moved there. It does not say whether
this pose spent its cells before too and was told as the fallback's refusal,
or newly spends them.

Reproduce, on main: `cargo nextest run -p sweep --test all -E
'test(=torus_touch_off_faces::near_misses_answer_by_the_closed_form_distance)'`.

GREEN pins the row at the default and least ε at main's reading
(`test_utils::pinned_red`), so it goes red the day this is settled.

## Done when

Either the pose answers as the row asks again, or the row holds a spent
section search as one of a crossed pose's refusals, with the reason that it
is right there, and the pin comes off.
