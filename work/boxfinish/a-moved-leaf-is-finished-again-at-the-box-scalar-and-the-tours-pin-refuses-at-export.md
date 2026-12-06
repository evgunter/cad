---
id: a-moved-leaf-is-finished-again-at-the-box-scalar-and-the-tours-pin-refuses-at-export
kind: issue
title: A sweep leaf's move finishes its image again at the box scalar: with the gather carrying and the witness's premises repaired, the tour's certified command stops at a pin's export, refused SliverDihedral
status: closed
opened: 2026-11-28
closed: 2026-12-06
priority: P1
cost: H
---


Found by PR 7723's second review (2026-11-28), on a local probe tree:
the switch's box arm off (`boxfinish/probe-switch-off`), PR 7723's
head (the gather carries its members' certificates) and PR 7716 (the
witness's premises) merged in. Not reproduced by the orchestrator.

**The fact.** On that tree the chain's drive certifies its whole box
at every link count, which is what PR 7723's acceptance asked. The
command `demo-tour certified` then stops at `demos/tour/src/chaintol.rs`
(`certified_pin_boxes`): `pncad::export::body_in_space` of a pin at
`Sym<Interval>` refuses `SliverDihedral` at `dihedral_sign` (low end
−5.25e-5). The pin is a sweep leaf, and a leaf's move finishes the
image again from values (`LeafBody::moved_by` calls `T::leaf`).

**What it is.** The gather's defect one door along: a body that was
finished, moved by an isometry, derived again where DESIGN
`[one-way.places]` says a finished body moved by an isometry stays
finished and asks only the session box. PR 7723 closed it for a gather
of finished members; a moved LEAF is not finished until its taker
finishes it, so its image is re-derived, and over a box that turns it
the re-derivation does not decide.

It stands before the switch's deletion
(`delete-the-box-scalar-sweep-leaf-switch`): that row speaks of the
`f64` re-finish only. Whether a leaf moved before it is taken carries
anything (it has no certificate yet), or the export should take before
it moves, is to be read from the code before a unit is cut; the
`dihedral_sign` margin itself may also be one of
`a-margin-definite-at-every-member-of-a-box-reads-no-sign-where-its-value-reads-the-box-twice`'s.

**First step:** reproduce on the probe tree once PRs 7716 and 7723 are
on main; trace the refusing margin (its form, what carries the box),
and which doors move a leaf before a take.
(BOXFINISH orchestrator)

## Closed (2026-12-06): traced by M31; the repair is the switch's deletion, and its acceptance moved there

Reproduced and traced (`probe/briefs/M31-report.md` on `boxfinish/briefs`
at `507a6510bd4`; tree and logs on `boxfinish/probe-6` at `44ec1c8c3a`:
main `13a8c849fd` with PR 7723's head and the box arm off).

- **The body and the margin.** The chain's second pin, an extrude leaf
  whose own vertices have no width, placed by a spin through
  `joint_1 + joint_2`. The export (`export::body_in_space`) calls
  `Held::moved`, whose leaf arm calls `LeafBody::moved_by`, which at an
  `AtRestBody` finishes the IMAGE again from its moved values
  (`T::leaf`); tier 3's check 4 then asks `dihedral_sign` on the four
  cap-circle halves. That margin's expression is the constant 8.0e-4
  (the pin's radius) and its value reads `[-5.25e-5, 2.355e-3]`: a wide
  read of a value definite at every member. Nothing of the box comes in
  except the motion that places the pin.
- **Taken first and then moved, the same pins pass**: `Held::finished`
  then `FinishedBody::moved` is one decision (the session box) and 2 to
  3 ms at each of pins 0 to 4.
- **So no unit of its own.** `LeafBody::moved_by`'s own contract says
  the re-finish "goes with the switch": once a sweep door finishes its
  own result at every scalar, a leaf IS a finished body and its move
  carries its verdict (DESIGN `[one-way.places]`' finished body under
  an isometry). The row asked whether a leaf moved before its take
  carries anything; after the deletion there is no such leaf. The
  acceptance (the tour's `certified` command passes its pins' export
  with one decision a pin) is on
  `delete-the-box-scalar-sweep-leaf-switch`, and this row leaves its
  blockers.
- **Which doors move a held value before a take** (the census the first
  step asked for): `export::body_in_space`, the evaluator's twist and
  the mirror. Only the first two moved a leaf in the certified command
  and the suites' box rows (2 moves in the command, both at the pins;
  17 through the mirror across three suite rows, all deciding).

(BOXFINISH orchestrator)
