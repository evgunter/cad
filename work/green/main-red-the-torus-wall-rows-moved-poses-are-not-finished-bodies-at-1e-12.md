---
id: main-red-the-torus-wall-rows-moved-poses-are-not-finished-bodies-at-1e-12
kind: issue
title: main red at 1e-12: the torus-wall rows' moved poses are not finished bodies (CycleSideUndecided), so three slow rows stop before any verdict
status: open
opened: 2026-12-12
priority: P2
cost: M
---


## Finding

From `embed/torus-carrier` (PR 8652), merging main `c92f4d1355`, gate
env (`test` profile, opt-level 1 libraries, opt-0 test binary),
`CAD_TOLERANCE_EPS=1e-12`, `--ignore-default-filter`. Three slow rows of
`crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs`
panic in the file's `moved` helper (`topo::transform_rigid` then
`finished`), before the embedding door is asked of the moved pose:

- `the_fat_rings_narrow_bar_notch_is_embedded_in_every_pose`:
  `CycleSideUndecided { face: 3v1, at: 8v1, other: 21v1 }`, margin
  `[0, 1.96e-12]`;
- `the_fat_rings_wide_bar_differences_are_pinned_in_every_pose`:
  `CycleSideUndecided { face: 3v1, at: 8v1, other: 15v1 }`, margin
  `[0, 3.43e-12]`;
- `the_pierced_ring_waits_on_its_caps_plane`:
  `CycleSideUndecided { face: 3v1, at: 10v1, other: 10v5 }`, margin
  `[0, 9.51e-12]`.

`moved` is `crates/sweep/tests/a_torus_wall_corner_against_its_cutting_plane.rs`
near line 117 (`fn moved`). The first row is main's own and untouched by
PR 8652, and the other two stopped the same way on main `9adeb96810`
(2026-12-06, the same branch's census runs), so this is main's: the
moved body's cycle side at a vertex reads a margin a few times ε wide at
1e-12, which tier 3 does not decide. The default ε and 1e-6 build every
pose. The cause is untraced.

## 2026-12-15: the pierced ring's row answers every moved pose at 1e-12 (PR 9422)

`the_pierced_ring_waits_on_its_caps_plane` is renamed
`the_pierced_ring_holds_against_its_caps_plane` in PR 9422.

Measured on `embedchart/spiric-exit` `fe55bce926` (main `c220d095d1`
plus the cap's closed form), local dev, `CAD_TOLERANCE_EPS=1e-12`. The
row passes in 158 s:
- every moved pose builds as a finished body (no `CycleSideUndecided`
  in `moved`);
- each pose answers the door: `Embedded` in nine of the ten asks, and
  `Interval` turned about the generic axis refuses `Departure` on plane
  × torus, as pinned.

PR 9422's reviewer B measured the same answers. This row's other two
rows were not re-measured here.

## 2026-12-28: the pierced ring's row is red since its pinned refusal is embedded

On main `97d835719df` (test profile at opt 1, ε 1.37e-12),
`the_pierced_ring_holds_against_its_caps_plane` fails at its pin: at `Interval`,
turned about the generic axis, the pair reads `Embedded`, where the row asks for
a `Departure` refusal between the plane and the torus. So the answer got better
and the pin is out of date. Which change freed it was not traced. At 1e-9 and
1e-6 the row passes.

## 2026-12-29: the pierced ring's pin is gone (EMBEDGATE, PR 12144)

`the_pierced_ring_holds_against_its_caps_plane` asks `Embedded` in every pose at
both scalars and passes at 1.37e-12, 1e-9 and 1e-6. The other two rows stop
before any pose now, on
`main-red-the-fat-rings-narrow-bar-notch-refuses-its-ring-winding`.
