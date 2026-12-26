---
id: a-mate-onto-a-face-of-a-familys-member-passes-the-door-and-refuses-at-evaluation
kind: issue
title: A mate onto a face of a family's member is taken by the edit door and refused at evaluation
status: open
priority: P3
cost: M
opened: 2026-12-23
---


Found by COINCIDE's checked-edit unit
(`a-residual-in-two-placed-poses-names-no-solve`), 2026-12-23, on the
corpus document `kitchen_sink`.

`DocEdit::AddConstraint` takes a plane mate whose `to` selects a face of a
family read whole, the face's name saying which member
(`Member { at: [(c, 0)], of: … }` of the ring of two blocks). The edit
door admits it on purpose: `selection_body_kind`
(`crates/editor-core/src/edit.rs:1680`) answers `Placeable` at a mate
side, "a pattern's copies, the name's `Instance(i)` saying which one", and
`Doc::read_fault` (`crates/editor-core/src/doc.rs`) exempts `Placeable`
from the family rule for the same reason. The evaluation of the placement
then refuses the side: `Mate(SideUnevaluated { side: To, refusal:
WrongOperand { expected: "body", found: "family" } })`, and the gesture
door (`Recording::constrain`) answers `SeatUnread`.

So the two halves disagree about whether a side may read a family whole.
Either the evaluation reads the member the name says, or the door refuses
and names the indexed read (`xs[0]`). Until then `coincide::edit::family`
withholds a mate whose side would read one, and a finding between a copy
and a family's member keeps the general words.

- 2026-12-24, tracker clean-up: P3, from unbanded: the door and the evaluation disagree about one read, and the refusal is loud.
