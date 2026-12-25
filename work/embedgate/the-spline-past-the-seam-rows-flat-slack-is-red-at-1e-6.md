---
id: the-spline-past-the-seam-rows-flat-slack-is-red-at-1e-6
kind: issue
title: The spline-past-the-seam row holds a flat 1e-11 slack, and at 1e-6 reads 7.7e-10
status: open
opened: 2026-12-25
priority: P2
cost: E
---


## What

`sweep::all germ_sphere_torus_placements::a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded`
(`crates/sweep/tests/germ_sphere_torus_placements.rs:526`) asks that an extent
bound read up to a line move by under a flat `1e-11` (`:572`), whatever the
run's ε. At ε 1e-6 one torus face's u is stored from `-7.7e-10` and read from
`0`, so the row fails. It passes at 1e-9; at the least ε it stands down.

It has been red at 1e-6 since PR 10207 (EMBEDGATE, a spline's end past its
line) landed it: run locally at that merge `99f141d9926` it reads `FaceKey(2v3)`
stored from `-7.735811669631559e-10`, and on main `9553aac6b8` from
`-7.716323705902903e-10`. Pinned red at 1e-6 at main's reading (`:526`), on
GREEN's `main-red-the-spline-past-the-seam-row-holds-a-flat-slack-at-1e-6`.

## Fix

State the slack from what the spline's fit is held to at the run's ε, or say
in the row why the overshoot is bounded apart from it, and unpin.

## Reproduce

    CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact \
      germ_sphere_torus_placements::a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded
