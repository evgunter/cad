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
