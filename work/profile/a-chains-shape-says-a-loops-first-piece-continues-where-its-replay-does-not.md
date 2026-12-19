---
id: a-chains-shape-says-a-loops-first-piece-continues-where-its-replay-does-not
kind: issue
title: chain_shape_random's seed 0x27b98d99b5178d69 is red on main: a Loop's shape says piece 0 continues the one before it, against the replay's construction
status: open
opened: 2026-12-17
priority: P2
cost: M
---


## Finding

`profile::all chain_shape_random::a_chains_shape_walks_what_its_replay_walks` (`crates/profile/tests/chain_shape_random.rs`) panics at `:907:30` under the seed one nightly drew: `CAD_FUZZ_SEED=0x27b98d99b5178d69 CAD_FUZZ_EFFORT=1`.
- It is red on main at `8bb750d9d5` and on `embedgate/gate` at `1d77c0819f` under that seed, run locally on 2026-12-17.
- It showed up in PR 9444's nightly (run 49857756573, job 153747109979, default ε, shard 1 of 3). Main's own nightlies drew other seeds, so they have not shown it.
- It is not the at-rest gate's: the gate does not run in `profile`.

The panic:

```
the shape says piece 0 continues the one before it (false), against the replay's construction: [false, false, false, false] (Loop): [Angle(1.5707963267948966), At(Point2 { x: 1.0, y: -2.0 }), FilletArc { radius: 0.4114894455043109, spec: Radius { r: 1.5792095661179713, side: Right } }, At(Point2 { x: 1.0, y: -3.0 }), Toward { dx: -1.0, dy: -0.5 }, LineTo(StartArriving)]
shape Ok(ChainShape { schedule: Schedule { steps: [[], [], [], [], [Scheduled { settles: Fill(Piece { step: 2, role: RunIn }), window: [0, 1, 2, 3, 4], trails: false }, Scheduled { settles: Fill(Piece { step: 2, role: Arc }), window: [0, 1, 2, 3, 4], trails: false }, Scheduled { settles: Joint { at: Piece { step: 2, role: Arc }, continues: false }, window: [0, 1, 2, 3, 4], trails: false }, Scheduled { settles: Fill(Piece { step: 2, role: RunOut }), window: [0, 1, 2, 3, 4], trails: false }, Scheduled { settles: Joint { at: Piece { step: 2, role: RunOut }, continues: false }, window: [0, 1, 2, 3, 4], trails: false }], [Scheduled { settles: Fill(Piece { step: 5, role: Leg }), window: [5], trails: false }, Scheduled { settles: Joint { at: Piece { step: 5, role: Leg }, continues: false }, window: [5], trails: false }, Scheduled { settles: Joint { at: Piece { step: 2, role: RunIn }, continues: false }, window: [0, 1, 2, 3, 4, 5], trails: false }]] }, entered: [Entry, Angle, DirectedPlain, RadiusArrival, RadiusArrivalAt, DirectedPoint] })
replay Ok(())
```

As printed, the two sides agree. The shape's flag for piece 0 reads `false`, and the replay's construction reads `[false, false, false, false]`. Yet the check reports them as disagreeing at piece 0. So the comparison may read a different index or flag than the message prints, or the message misreports what was compared. Not diagnosed.

## What closes it

The seed is diagnosed and fixed, and the seed is pinned as a fixed case of the row.
