---
id: at-one-seed-a-pipe-run-with-two-crossings-refuses-a-tube-edges-description-at-1e-6
kind: issue
title: At one seed, a pipe run with a hole and a branch crossing it refuses to shell at 1e-6: a tube edge's description finds no rung (LadderEmpty)
status: open
opened: 2026-12-31
priority: P2
cost: M
---



## What

`shell_pipe_tee::a_shell_does_not_depend_on_where_the_seams_are`, the fuzz row that SHELL's PR 11443 ("Shell a pipe tee and a cross-drilled rod whose seams the inset slides") brought to main between the 12-29 and 12-30 nightlies, was red at ε 1e-6 in the 12-30 nightly at its seed. It replays red on main `2c3afab539c` (GREEN lane B, round 16), and passes there at the default seed `0x5eed1224`. The draw:

```text
0.0013266928745129846 thick, 4 arcs at 31.181024663770863°, [Cross { r: 0.005232236365493712, hole: true, z: -0.009, turn: 64.39709288986853, off: -0.00035051514903043787, spin: 221.86810182981117, through: true, arcs: 3 }, Cross { r: 0.005118834418698989, hole: false, z: 0.009, turn: 279.92282293995413, off: -0.00025695150146242286, spin: 93.99584329173251, through: true, arcs: 3 }]
it shells, got Face { face: FaceKey(1v1), error: Op { edge: None, error: DescriptionUncertified { edge: Keyed(EdgeKey(27v1)), error: AnalyticRung3(Tube(LadderEmpty { extent: 3.463156637783903e-5, floor: 8e-6 })) } } }
```

So a run 1.3 mm thick with a hole and a branch through it, each of three arcs, refuses because one edge's analytic description on a tube finds no rung: the extent it must cover, 3.5e-5, is above the ladder's floor of 8e-6. The row lists the refusals it accepts (a reading in band, a cut touching a hole or ending too near its corner, an inset wall with other faces), and this is none of them.

It is a fuzz seed, so it is held here and not pinned: the row is not changed, and the seed is the witness.

## Done when

The draw shells at its volume, or the refusal is shown to be a reading in band and the row's list of known refusals names it.

```sh
CAD_FUZZ_SEED=0xf2a5ca55c0fcc7ea CAD_FUZZ_EFFORT=1 CAD_TOLERANCE_EPS=1e-6 cargo test -p sweep --test all -- --exact shell_pipe_tee::a_shell_does_not_depend_on_where_the_seams_are
```
