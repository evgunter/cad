---
id: the-millimetre-bore-decides-no-germ-plane-normal
kind: issue
title: ray_wall_margin_twins' millimetre bore decides no bool_germ_plane_normal, so the levered-by-the-radius pin goes vacuous (pinned red at every row)
status: open
opened: 2026-12-09
priority: P3
cost: M
---


Filed by GREEN (`green/main-reds-12-10`, 2026-12-10), from
`work/green/main-reds-ring-clearance-counts-and-ray-wall-bore-under-all-features.md`.

## Finding

`crates/sweep/tests/ray_wall_margin_twins.rs`
`the_bores_carrier_directions_are_levered_by_the_radius_at_both_scales`
bores a plate with a pipe at a millimetre and a metre scale and pins
every `bool_germ_plane_normal` margin (the plate face's normal, levered
by the joined germ sites' reach through `UnitVec3::levered` in
`crates/topo/src/boolean/join.rs`) at the radius. At the millimetre
scale the subtract decides no `bool_germ_plane_normal` at all:

```
the bore decides bool_germ_plane_normal at 1e-3
```

So either the millimetre bore now joins by an arm that mints no germ
normal (and the pin wants a fixture that reaches the read), or a
decision that should be read is skipped. Which is owed here; the metre
scale's reading is not measured (the row stops at the first scale).

Red on every `k-lint (dev-probe)` nightly read back to 45117679717
(2026-11-23, main `dc263f8553`) and in the `--all-features` suite;
unbisected past that (the older nightlies' logs were not read).

GREEN pinned the row red at every ε row
(`test_utils::pinned_red::row`), so it goes red the day the bore
decides the read again; un-pin it with the fix.

Reproduce: `cargo test -p sweep --features probe --test all --
ray_wall_margin_twins::the_bores` (with the pin removed).

Why HONEJOIN: the read is `join.rs`'s germ-plane normal (HONEJOIN's
ground, `paths`), and this slate holds the ray-wall twins' other row
(`ray-wall-twins-fire-different-predicates-at-1e-6`). SPLICE's PR 8579
(`splice/germ-plane-since-7920`) reworked the sector side readings two
weeks after this row was already red, so it is not the merge that
moved it.
