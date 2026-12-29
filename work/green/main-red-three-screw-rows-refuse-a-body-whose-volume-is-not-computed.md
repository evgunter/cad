---
id: main-red-three-screw-rows-refuse-a-body-whose-volume-is-not-computed
kind: issue
title: main red: three screw rows refuse, the result's volume not computed
status: open
opened: 2026-12-29
priority: P2
cost: M
---

(SECTARMS implementer, beside the run on two nets, which does not cause it: the
three refuse alike with that reading switched off in the same binary.)

Red at ε 1e-9 on that branch with main `1d9d98c769` merged in, each run alone:

- `screw_walls_turned_and_bored::a_cylinder_and_a_thread_agree_either_way_round`,
  at `bar`
- `screw_walls_turned_and_bored::threads_of_coarse_iso_sizes_are_cut`, at
  `M3 x 0.5 from 0.05, in from the start to a turn`
- `screw_walls_turned_and_bored::threads_of_fine_iso_sizes_are_cut`, at
  `M8 x 1 from 0.05, in from the start to a turn`

Each panics at `crates/sweep/tests/screw_walls_cut_square.rs:140`:

    the Boolean's result is not a finished body, so no body is returned: a
    solid's volume could not be computed to check that it is not inside-out:
    the kernel cannot yet measure a face of this kind

The build was `cargo test -p sweep --test all`, with the crate's own default
features. Not run on a bare main, nor under nextest's profile, and the change
that turned them was not looked for.

## Done when

The three pass at the default ε, or are pinned with the row that holds them.
