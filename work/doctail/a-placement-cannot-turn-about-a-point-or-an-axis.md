---
id: a-placement-cannot-turn-about-a-point-or-an-axis
kind: issue
title: A copy seated by a mate cannot be turned about its seat by one relative angle, since a value beside the mate is a heading on the target's axes
status: open
opened: 2026-10-02
priority: P3
cost: M
design: true
---


Found by SHOW's `bench-on-a-gauge` (PR 3840), writing a turntable the
way a user would.

## What

A `Placement` step is `Step::Rigid` — rotate about an axis through the
ORIGIN, then translate — or `Step::Literal(Frame)`
(`crates/editor-core/src/placement.rs`, `pub enum Step`). So "turn this
gauge by `swing` about the vertical through the bench's centre" has no
one-step spelling. The tour writes it as a three-step chain,
`[Literal(to the pivot), Rigid(angle = swing), Literal(from the
pivot)]` (`demos/tour/src/assembly.rs`, `turntable`). A single `Rigid`
step cannot do it either: its translation would have to be
`c − R(swing)·c`, which is trigonometry over the parameter.

Two related gaps sit at the same step:

- No step reads a `Datum::Axis`, though `PatternKind::circular` places
  about one and the evaluator already builds that motion
  (`Affine3::rotation_about_axis`, `eval/wire.rs`). A gauge can't turn
  about the hinge axis the document already names.
- There is no rotation-only constructor. A turn spells three zero
  translations and an axis of three scalar expressions
  (`turn_about_z` in the tour, a scene-local helper).

`Node::Transform` holds the same `Placement`, so it shares all three.

## Shape of a fix (the owner's call)

A rigid step with an axis ORIGIN (or a step reading a `Datum::Axis`
node), plus a rotation-only constructor. Keep the bits of today's
one-step `Rigid` unchanged (P1's exactness rule).

## Parked on the D10 hold (2026-10-17, WIRE triage)

Read against the tree at `fd218851f9`. `placement::Step` is unchanged, but stage 3 retires `Step::Literal`, `Node::Transform` and `Node::Datum`, and poses move by lengths and angles through mates; re-check the turntable after D. Parked on `transform-retires-into-a-placement`, the INTENT row whose landing reaches this ground, and moved to WIREHOLD by WIRE's priority-seam cut, keeping its id.

Signed (WIRE orchestrator).

## Re-checked after D10 (2026-11-01, WIRE orchestrator)

From the read-only `wirehold-triage` against origin/main 8509df2510. INTENT closed on 2026-10-30, and every trigger this row waited on has fired.

**Changed. The axis half is answered; the pivot half stands.**
- `Step` is gone (D). `PoseDef::Spin { about: Axis read }` (`pose.rs:276-284`) spins any pose about any axis.
- The tour's turntable still spells `p + R(swing)·(spot − p)` as trig formulas (`demos/tour/src/assembly.rs:731-756`), because instance values chart on the target's axes (`Coord::Spin(TargetAxis::Z)`, `:765`). The tour header lists this as a finding (`:70-74`).

What is left: an instance's values cannot turn a copy about a pivot or an axis pose. That is closer to a design fork than a fix: designer pair first.

Moved from WIREHOLD to DOCTAIL on 2026-11-20, by `git mv`, when WIREHOLD merged into DOCTAIL: WIREHOLD held no P0 or P1 row, so no sitting would dispatch it on its own (`work/README.md`, Track size), and its charter is one DOCTAIL carries.

## Re-checked with `Node::Datum` back (2026-12-11, PR 8979)

`Node::Datum` did not retire: it landed on 2026-11-22 (D10 `[placement.datums]`, `formwords/datum`), as a placement whose source is nothing. PR 8979 re-checked whether the tour's turntable should be a datum, with the parts seated on it.

It does not help. A datum's values chart on its target space's axes, and so do the values of every copy mated to it (D10 `[placement.datums]`: "its values chart the rest on the target space's axes"). If the near post were seated on a turntable datum spun by `swing` about the pivot, its own slides and spin would still be measured on the world's axes. Each bundle would still carry `swung`'s trig, and the datum would add a node without removing a formula. The pivot half of this row stands as the 2026-11-01 section states it. PR 8979 put the tour's datum on the bracket's trim plane instead.

## The tour turns about a pivot without trigonometry (2026-12-26, PR 11609)

`Coord::SpinAbout` spins a copy about an `Axis` read in the target space,
so the pivot half has a spelling too:

- **The turntable.** The bench is built square in a space of its own, and
  one placement of its `⊔` in the world is spun by `swing` about the `z` of
  a datum at the pivot. The 2026-12-11 section is right that a datum does
  not help parts mated straight into the world, whose values stay on the
  world's axes. It is the space of its own that does it.
- **A joint in a chain.** Each link's joint is mated point on point to
  its parent's far end and spun by `Coord::Spin` about the world's `z`. No
  sine or cosine, but the value is the link's heading, the sum of every
  joint before it.

What is still not said well is a copy seated on its parent and turned about
the seat by one RELATIVE angle. A value beside the mate is a heading on the
target's axes, and `SpinAbout` beside a frame mate is refused, since the
mate leaves no turn. It can be said by turning a frame that the mate reads
(`PoseDef::Spin`), which builds the same chain and certifies worse
(measured in
`work/demos/chain-links-are-placed-by-written-out-kinematics.md`). Whether
that is worth a door is this row's question, and DOCTAIL's to answer or to
close.
