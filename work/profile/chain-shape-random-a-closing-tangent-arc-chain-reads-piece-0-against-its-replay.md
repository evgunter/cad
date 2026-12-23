---
id: chain-shape-random-a-closing-tangent-arc-chain-reads-piece-0-against-its-replay
kind: issue
title: chain_shape_random: seed 0xcf882d40c459f94b finds chain_shape and replay disagreeing on whether piece 0 continues, on a chain closed by a tangent arc and LineTo(StartArriving)
status: closed
opened: 2026-11-23
priority: P1
cost: M
closed: 2026-12-17
branch: profile/chain-shape-closing-arrival
---


Found by GREEN's U17 on probe run 45310731023 (`test (kernel)`, default ε), at `origin/main` `82273ca89b` plus a diff that touches no profile code. `profile` `chain_shape_random::a_chains_shape_walks_what_its_replay_walks` (`crates/profile/tests/chain_shape_random.rs`, the panic near :583) is a counterexample search. This seed fails it:

```
[fuzz] chain-shape-random: seed=0xcf882d40c459f94b effort=1
the shape says piece 0 continues the one before it (false), against the replay's construction: [false, false, false]:
[At(Point2 { x: -4.0, y: -2.0 }), Toward { dx: -1.0, dy: 0.5 }, Line(0.8736741749754569), Angle(0.7853981633974483), TangentArcTo(Point(Point2 { x: 2.0, y: -5.0 })), LineTo(StartArriving)]
shape Ok(ChainShape { pieces: [Piece { step: 2, role: Leg }, Piece { step: 4, role: Leg }, Piece { step: 5, role: Leg }], continues: [false, false, false], entered: [Entry, PlainPoint, DirectedPlain, DirectedPoint, DirectedIncoming, DirectedPoint] })
replay Ok(())
reproduce with CAD_FUZZ_SEED=0xcf882d40c459f94b CAD_FUZZ_EFFORT=1
```

PR 7670's own gate drew another seed and passed. So this is a defect the search found, not a red every run meets. The closing `LineTo(StartArriving)` arrives along the first leg's direction, so a reading where the closing piece and piece 0 continue is plausible, and one of `chain_shape` and the replay disagrees with it. Which is right was not judged. The last changes near here are DOCTAIL's (`5c28add626`, "a circle's stations and a lone arc's tangent closer continue"). Owed: replay the seed, decide which side is wrong, fix it, and pin the chain as a deterministic row beside the fix.

## Another seed (SPLICE's PR 8039 gate, run 46999068074, 2026-12-03)

A seed on the hosted gate reads piece 1 against its replay, on a chain
that PR does not touch (it changes no `profile` code):

    the shape says piece 1 continues the one before it (true), against the
    replay's construction: [false, true, true, false]
    reproduce with CAD_FUZZ_SEED=0xee83961c89a3c19d CAD_FUZZ_EFFORT=1

(`crates/profile/tests/chain_shape_random.rs:583`). The chain opens
`At(4, 5)`, `LineTo` the same point, then tangent lines and an arc.

## Another seed (PYDOOR's PR 8464 gate, run 47614268320, 2026-12-05)

The PR adds the open-chain lowering beside the loop's. The loop's
lowering output is unchanged, and `chain_shape` is untouched. This seed
reads piece 0 against its replay on a chain that a fused fillet opens
and `LineTo(StartArriving)` closes (eps row of `test (kernel)`):

    the shape says piece 0 continues the one before it (false), against the
    replay's construction: [false, false, false, false]
    [Toward { dx: 0.0, dy: 0.5 }, At(Point2 { x: 1.0, y: -2.0 }), FilletArc { radius: 0.7217297840225327, spec: Via { q: Point2 { x: -5.0, y: 0.0 }, target: Point(Point2 { x: 1.0, y: -5.0 }) } }, Toward { dx: -1.0, dy: -0.5 }, LineTo(StartArriving)]
    reproduce with CAD_FUZZ_SEED=0x7df3af42a0e9010d CAD_FUZZ_EFFORT=1

Piece 0 is the fillet's straight run in and the closing leg is a
straight line along it, so the seam is the one joint
`StartArriving` constructs. `joint_agrees` reads it as continuing
(constructed, dot > 0), and `chain_shape` says it does not.

## The same shape on an open path (REPEAT's PR 8664, 2026-12-06)

PR 8664 runs the joint check on open chains too (`path_joint_agrees`,
beside `joint_agrees` in `crates/profile/tests/chain_shape_random.rs`). A
local run at `CAD_FUZZ_EFFORT=10` met the second seed's shape, a
`line_to` to the point the tip already holds:

    the shape says piece 1 continues the one before it (true), against the
    replay's construction: [false, true] (Path): [At(-4, 1), LineTo(Point(-4, 1)), Tangent, Line(1.99)]
    reproduce with CAD_FUZZ_SEED=0x94118b6453c515e5 CAD_FUZZ_EFFORT=10

It also met `[At(0, -1), LineTo(Point(0, -1)), Line(0.70)]` (seed
`0x752091cd9381dd7a`) and `[At(2, -5), LineTo(Point(2, -5)), Line(2.87)]`
(seed `0xabe4cee9020d1dd1`), about one effort-10 run in three. In each,
the replay keeps a zero-length first leg. The check reads the joint
after it as not running one way, since a zero vector's dot is 0. The
walk says the line continues it.

To keep the new coverage from reddening gates, `path_joint_agrees`
reads a zero-length leg's joints as no evidence. The loop check
`joint_agrees` still reds on it, as this row's second seed shows. One
fix decides both: the replay refusing a zero-length straight leg (the
walk then refusing it too), or both checks reading one as no evidence.

## Closed

Two defects, one on each side.

**The shape was wrong on the closing seeds** (`0xcf882d40c459f94b`,
`0x7df3af42a0e9010d`). A straight close declared to arrive tangent
(`line_to` or `continue_to` with `Start.arrives_tangent()`) passes the
replay's check only where it runs along the entry's direction, and the
replay constructs the seam's joint (`seam_joint`, `SeamArrival::Checked`).
Onto a straight first piece, a leg or a fillet's run in, the two pieces
then lie on one line, which validation and the sweep read as one run.
`chain_shape`'s walk now says the seam continues there
(`Walk::arrive_along_the_first_line`, `crates/profile/src/path/shape.rs`),
so the edit door's partition draws the run the sweep builds.

**The replay was wrong on the zero-length seeds** (`0xee83961c89a3c19d`
and the three path seeds). A `line_to` onto the point the tip holds drew
a leg of no length and read the `+x` stand-in of `chord_director` off
it, as the joint a following `.tangent()` constructs. `line_to` now
refuses an exactly zero chord as `NonpositiveLeg` (`line_director`,
`crates/profile/src/path.rs`), as `line` and `continue_to` refuse theirs;
a close from the entry with nothing drawn still refuses for its order
first. Its sibling, an `arc_to` by bulge onto the tip (as a path's first
leg it built), refuses `DegenerateArcChord` in `arc_bulge`. The test's
zero-leg escape in `path_joint_agrees` is gone.

Pinned (`crates/profile/tests/chain_shape_random.rs`):
`each_chain_the_search_found_is_compared_alike` (every seed of this row
written out, the two bulge siblings, and the after-a-leg case of
`a-zero-length-line-leg-refuses-as-a-tangent-junction`), and three new
rows of `each_continuation_the_shape_reads_is_the_replays_construction`.
`recorded_directions::a_chord_with_no_length_is_refused_in_every_lane`
re-pinned: the value lanes now name the leg.

Search: at `CAD_FUZZ_EFFORT=50`, no run meets either class of this row.
About 4% of runs still go red in `joint_agrees` on two arcs on one
circle by grid coincidence that the redraws fail to dispel, a residue
of the check, not of the shape:
`chain-shape-random-two-arcs-on-one-circle-by-grid-coincidence-outlast-the-redraws`.
