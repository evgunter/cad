---
id: a-lattices-fillet-record-names-its-arc-by-an-index-into-the-chain
kind: issue
title: The lattice records a fillet's arc and its piece role by an index into the vertex chain, and a segment that is not an arc there is refused at read rather than unwritable
status: open
opened: 2026-12-06
cost: E
priority: P4
---


Found by BOXFINISH's constructed-loop sweep (a record beside a
collection, indexed alike, whose entry must match the arm of the
other's entry). That unit folded the lattice's vertex into one
`Leaving` (`Line { director }` or `Arc(BuiltArc)`), so a vertex can no
longer hold an arc and a director; two records beside the chain still
presume an arm by index.

- `path::Core::fillet_arcs: Vec<FilletArcRecord<T>>` holds `leaving`,
  a vertex index whose segment the record says is the fillet's arc.
  `Core::fillet_carries_its_tangency` reads `self.verts[leaving]
  .leaving.arc()` and, where it is a line, refuses
  `PathError::UnderdeterminedLeg { site: "a recorded fillet arc whose
  segment is not an arc" }`: a bookkeeping desync reported in a user
  refusal's words (the existing row
  `work/profile/profile-refusals-say-what-they-mean.md`
  names the same raise as a misrendering; this row is about the state
  being writable at all).
- `path::Core::pieces: Vec<Option<Piece>>` names each segment by its
  step and role; `record_fillet_arc` claims `PieceRole::Arc` just
  before the emission, and nothing but that ordering ties the role to
  the segment being an arc (`tests/common/mod.rs` checks it after the
  fact: "is {p}'s fillet arc but is straight").

A fillet arc that carried its own record (the radius it was drawn at
and the step that bound it, inside `Leaving::Arc` or the `BuiltArc`)
would make the first unwritable and the second derivable. Not fixed
on the finding branch: the fillet's record is not a recorded
direction, the unit's fence.

**Where the pairing is held today (PR 8472's review, 2026-12-06).**
`path.rs`'s `PAIRED` ("a recorded fillet arc must be the vertex its
emission leaves") is a `debug_assert_eq!` beside every emission that
takes `record_fillet_arc`'s index: four in `path.rs` (the two seam
fillets' retrim, `leaving == verts.len() - 1`; the interior emissions,
`leaving == verts.len() - 2`) and one in `path/family.rs`. In release
nothing holds it until `fillet_carries_its_tangency` reads the
index back and refuses `UnderdeterminedLeg`. The fix this row asks for
(the arc carrying its own fillet record) would retire all five, since
there would be no index to pair.

**2026-12-24, tracker clean-up.** Banded P4, cost E: a type made tighter, with no wrong answer.
