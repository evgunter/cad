---
id: pncad-py-copies-the-edit-doors-slot-dimension-rule
kind: issue
title: pncad-py copies the edit door's slot-dimension rule and VR6's lone zero by hand, because SlotId::dimension_fault and Node::formula_dimension_fault are pub(crate)
status: open
opened: 2026-12-05
priority: P3
cost: E
---


Found by BIND's façade audit (`the-python-facade-holds-code-that-is-not-a-call-to-the-rust-facade`).
`crates/pncad-py/src/py/doc.rs` holds two copies of the edit door's rule:

- `slot_expr` checks a formula's dimension against `SlotId::expr_dimension` and reads a lone `0`
  as that dimension's zero (VR6).
- `Node::check_slots` runs that check over every slot of a node before insert, then throws the
  node away (`Doc.place`, `Node.datum`, `Node.instantiate_part`).

`py/pose.rs` `scalar_at` holds a third copy, used by the pose, mate-value and `draw_on_face`
doors.

The kernel owns the rule, but as crate-private code:

- `SlotId::dimension_fault` and `Node::formula_dimension_fault` in `editor-core/src/node.rs`;
- `zero_at` / `zero_at_its_slots` and the pose lowering in `edit.rs`.

`slot_admits` is public and answers only yes or no; it does not hand back the formula with its
zero placed. So the binding re-spells the zero.

What fixing it is: a public door that answers the formula as a slot writes it, for example
`SlotId::admit(Formula) -> Result<Formula, EditError>`, and a node-level twin. `pncad-py` then
calls them, or drops its pre-checks where the insert door refuses in the same words.
