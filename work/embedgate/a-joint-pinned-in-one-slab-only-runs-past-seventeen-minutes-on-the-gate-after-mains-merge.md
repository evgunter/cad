---
id: a-joint-pinned-in-one-slab-only-runs-past-seventeen-minutes-on-the-gate-after-mains-merge
kind: issue
title: A joint pinned in one slab only runs past seventeen minutes on the gate after main's merge, where main's spline-wall certificate cleared the other pinned-corner rows
status: open
opened: 2026-12-20
priority: P1
cost: E
refs: [a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate]
---


## Finding

`sweep::all pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one`
(`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`) is the one
row of the gate's nine `CollapsedChart` reds that main's spline-wall
certificate did not clear. The nine were moved here from EMBED's
`a-spline-walls-self-pair-at-its-collapsed-side-has-no-certificate`,
which main closed in PR 9654.

On EMBEDGATE's merge of main into the gate (PR 9689), at the default ε
and dev profile, alone with the other eight:
- the other eight pass in 0.2 s to 3.8 s;
- this one was still running after 1,020 s, and was stopped.

It is not in the slow set, so the kernel job runs it at every ε. In PR
9561's kernel job (154966698003) it failed fast: 0.60 s to 0.65 s at the
default ε, 1e-6 and 1e-12. Main's certificate gets the loft past the
refusal it failed on, and the run then hangs. So the hang is a gate×main
interaction, and the merge's.

**It reaches a bounded refusal, slowly** (corrected 2026-12-21). In CI's
kernel job on PR 9689 (156425260579, opt-level 1) it fails after 854 s,
837 s and 491 s at the default ε, 1e-6 and 1e-12, refused
`Budget { Decisions 67,108,864 }` on the self-pair `4v1 × 4v1`; in PR 9561
it refused `CollapsedChart` at once. So it is not a search with no end:
the walk spends the decision budget, about fourteen minutes a leg, inside
main's `geom::NurbsSurface::area_floor` (`stretch_pieces` →
`cell_quotients` → `grid_pieces`), below. Locally at dev it was still
running at 1,020 s.

**Where it spends its time** (three `gdb` samples of the running test,
at 120 s and after): the gate's at-rest walk verifying a candidate's
stations. The path, outermost first:
- `validate::AtRestBody::embedded` → `clearance::embedded_at_rest` →
  `asked_at_stall` → `Sweep::run_at` → `walk`;
- `Candidate::on_face_stations` → `RegionMemo::station` →
  `cell_region::station_region` → `contain::station_placement` →
  `spline_region::spline_face_placement` → `read` → `carrier_walk` →
  `spline_trim::Trim::place` → `window_arms` →
  `chart_region::spline_chart_arms`;
- `geom_brep::pcurve_cache::chart_stretch_inf` → `nurbs_stretch_inf` →
  main's `geom::NurbsSurface::area_floor`, memoised per surface,
  computing `stretch_pieces` → `cell_quotients` → `grid_pieces`
  halvings.

A hypothesis, not checked: the wall's chart collapses a side to a point,
so its area element is zero along that side, and a floor's search for a
positive lower bound halves there without end.

## Fix

Check the hypothesis on the wall's net: whether `area_floor` terminates
on a net with a collapsed side, and how long it takes. If it does not,
the floor wants a bound at a collapsed side, or the trim's window arms
want to skip a floor they cannot read. Then place the work on the row
that owns `area_floor`.

## Cause (measured on `embedgate/area-floor-bound`)

The hypothesis does not hold, and nothing in `area_floor` searches without end:
- `area_floor` reads a fixed grid of pieces (`STRETCH_PIECE_SPLITS` halvings per axis). Instrumented, each computation took 0.1 ms on the degree (2, 1) walls, never in a symbolic session.
- It showed in the samples because the station reads rebuild the same ~100 walls, about 7,000 floors a second.

The run is no hang either: it ends at the at-rest walk's work bound. Alone, in dev, after 630 s it refuses
`EmbeddingUncertified { Budget { Decisions { max_decisions: 2^26 } }, a: 4v1, b: 4v1 }`,
charged throughout (23k tasks to depth 16, ~105k decisions a second). So the question met `[topology.tiers]`'s one fixed bound on its work as written; the bound was ten minutes of work here.

What spends it: face `4v1`'s self-pair at its collapsed side, where the rulings leave the side in one heading and part only at second order. PR 9654's first-order blow-up certifies no cell pair there at any depth, so the walk split them until the bound. The detail is in `a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate`.

## Fix

On `embedgate/area-floor-bound`, two readings refuse `RulingsWithinBand`, a variant of its own apart from `CollapsedChart`, where the wall's rulings across the cells' stretch of the side part by less than the band across the face's run from the side's vertex: `one_heading_at_collapse` for a pair, `unturned_at_collapse` for one cell. This is a linearisation of the rulings' parting over that run, not a proof that no depth certifies: no depth certifies only where the headings are exactly one, and a small face with a small nonzero angle may refuse here and lose a build. The readings only refuse.

The run now refuses typed in 0.4 s. The pin stays red, asserting the build main makes, and the second-order row holds it. Main asks no at-rest question there (`asked_at_stall` is the gate's), so this is no main bug, and main's own callers of `area_floor` never reach it.

**Reopened (2026-12-21, `embedgate/second-order-collapse`).** `RulingsWithinBand` and its two readings are removed: a refusal before the budget must lose no certificate a deeper walk would make, and their band test did not meet that (`early-band-refusals-the-design-does-not-record`). The pin again splits its self pair to the work bound, about ten minutes, so it moves to the slow set (`.config/nextest.toml`) until the order-two reading certifies it (`a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate`).

**Where it still walks to the bound (before the removal).** At a collapsed side whose vertex tier 3 kept no run from (no fan, tied to nothing), both readings stay silent, and such a wall still splits to the work bound: `a-collapsed-side-at-a-vertex-with-no-kept-run-walks-to-the-work-bound`. Whether DESIGN records this class of early band refusal is `early-band-refusals-the-design-does-not-record`.
