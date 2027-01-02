---
id: the-flared-cuts-have-no-test-until-a-torus-corner-of-a-meridian-and-a-spiric-is-read
kind: issue
title: Eight cuts of a pipe across its flared leg's joint are embedded once PR 10686 and the section ellipse are both on main, and have no test yet
status: open
opened: 2026-12-28
priority: P2
cost: E
refs: [10686]
---

## Finding

A pipe with a flared leg, cut across its elbow's joint, in eight cuts. Two
readings are needed, on two branches:

- the torus's corner of a meridian and a spiric (PR 10686);
- the section ellipse in closed form (`embedgate/section-ellipse-in-closed-form`),
  by which the cut's plane signs the cone across their ellipse. With 10686 alone
  all eight refuse there, `Uncertified { Departure }`, depth 40 spent.

On a scratch merge of both, main at `ac81a5ccb3` and PR 12045, all eight are
`Embedded` at ε 1e-9, 1e-6 and 1.37e-12, in 64 to 203 splits. With the closed form
switched off in that binary all eight refuse, at 1e-9.

## The bodies

- **Elbow:** the ring torus of radii 2 and 0.5 about `y`,
  `Revolution::Partial(1.5)` from the plane `z = 0`.
- **Leg:** the outline (0, 0), (0.5, 0), (0.7, 1), (0, 1) revolved about `y`,
  turned a quarter about `x` so that it runs up `z`, moved to `x = 2` and joined
  with the elbow.
- **Block:** the brick `x` in (off, 4), `y` in (-2, 2), `z` in (-5, 5), turned
  about `y` by ±acos(off / 2.1).
- `off` 1.2 and 0.7, both signs, the pipe less the block and the pipe within it.
- **Controls:** a leg of 0.5 or of 0.3 at its far end is embedded in all eight
  with 10686 alone.

The straight leg's rows are in 10686's
`crates/sweep/tests/a_pipe_cut_across_its_elbows_joint.rs`.

## Close when

Whichever of the two lands second adds the eight bodies to that file, asked at
the three ε, and closes `a-pipe-cut-across-an-elbows-flared-joint-refuses-between-the-cone-and-the-cut`,
the row of the refusal on 10686's branch.
