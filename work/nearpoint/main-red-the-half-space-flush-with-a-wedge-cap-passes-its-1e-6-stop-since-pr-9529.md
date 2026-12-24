---
id: main-red-the-half-space-flush-with-a-wedge-cap-passes-its-1e-6-stop-since-pr-9529
kind: issue
title: Main red (1e-6): the half-space flush with a frustum wedge's cap builds its union past the stop it is pinned to since PR 9529
status: closed
closed: 2026-12-23
opened: 2026-12-20
priority: P2
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

`sweep::all`
`a_plane_moved_to_a_cone_apex::a_half_space_flush_with_a_frustum_wedge_cap_builds_the_union`
(`crates/sweep/tests/a_plane_moved_to_a_cone_apex.rs`, the pinned stop
near line 552) is red at ε = 1e-6 only, the other way round from a
regression: the row pins the union to stop at that ε and it now builds.

```
the half-space flush with the wedge's cap: pinned to stop on ["y0 = 0.25, tan α = 0.015625, 0.5·ε over the cap, wedge ∪ half-space (start 32.004·ε)", "volume 24.00006791", "against 24.00006891"] at ε = 1e-6, and it passed
```

What the owner decides: whether the build at 1e-6 is right (then the
pin is lifted and the row says so) or the volume it builds is past
its bound (the old stop was a volume check, 24.00006791 against
24.00006891). P2: a pin that now passes, unless the build is wrong.

## The merge

**PR 9529 (`nearpoint/closed-loops`, merge `361a528204`).** Hosted
`probe.yml`, ε 1e-6, slow set: green (the stop still stops) at
`e579735040` (run 50624776754; only a `[skip ci]` render commit lies
between it and the merge's first parent), red at the merge (run
50623983787), and red at every later merge probed and on main
`984fda1259` (run 50615700562).

## Reproduce

```
CAD_TOLERANCE_EPS=1e-6 cargo nextest run --profile ci -p sweep --ignore-default-filter \
  -E 'binary_id(sweep::all) & test(a_half_space_flush_with_a_frustum_wedge_cap_builds_the_union)'
```

## Closed: the union it builds is right, and the pin is lifted (2026-12-23)

Still passing its stop on main `08d1119f6`. The brick's bottom face keeps
its own record, `z = −0.5ε`, and its hole ring lies on the wedge's cap
plane, `z = 0`. Read at its mean vertex the face stood `0.25ε` off, over
an area of 12: `1.0e-6` of volume. PR 9529 reads it through its record,
and the lever is gone.

The reference is the union's volume with the overlap integrated exactly
(mpmath, 60 digits; the row's own closed form, which takes the overlap as
`d · cap area`, is within `5e-17` of it at every pose). At ε 1e-6, all 24
unions are `(2/3)·d·cap` over it, to within `1e-13`: `2.441e-9` at the
pose the pin named (it was `9.97e-7` under), and at most `3.0e-7`
(`y0 = 1/512`, `tan α = 1`, `d = 0.9ε`). `d·cap` is the slab the two
cap planes leave open, so every reading is inside the honest ambiguity,
and inside the row's bound of `1e-9·V + 2ε·cap` by 3 times or more. Every
face is read in closed form, so the certified pad is 0. The row's tier 3
and `point_in_solid` checks pass at every pose. The row runs unpinned at
every ε.

Two more rows were pinned on the same term and passed their stops too,
with no row filed: `parallel_cylinder_join`'s
`seams_lying_on_the_walls_read_the_axes_across_the_region` and
`one_face_walls_read_their_axes_as_an_angle`. Their tipped caps read
through their own records now, and each run is within `2e-13` of its
closed form where it was `1.2e-7` to `2.8e-7` under. Both stops
stop at the merge's first parent and pass at the merge (`361a528204`), run
at ε 1e-6. Both pins are lifted in the same PR.
