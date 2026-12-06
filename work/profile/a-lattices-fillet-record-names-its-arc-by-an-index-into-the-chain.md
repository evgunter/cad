---
id: a-lattices-fillet-record-names-its-arc-by-an-index-into-the-chain
kind: issue
title: The lattice records a fillet's arc and its piece role by an index into the vertex chain, and a segment that is not an arc there is refused at read rather than unwritable
status: open
opened: 2026-12-06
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
  `work/profile/path-pending-fillet-miss-renders-as-an-overdetermined-junction.md`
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
