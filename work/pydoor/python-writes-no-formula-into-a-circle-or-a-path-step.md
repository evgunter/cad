---
id: python-writes-no-formula-into-a-circle-or-a-path-step
kind: issue
title: Python cannot write a profile whose circle or path step follows a parameter: the authoring calls take numbers, not formulas
status: closed
opened: 2026-12-23
closed: 2026-12-23
priority: P1
cost: M
branch: pydoor/formula-circles-and-steps
pr: 10250
refs: [python-writes-no-formula-into-a-path-step]
---


A profile's coordinates and radii are formulas in the document
(`SlotId::Profile`, `crates/editor-core/src/node.rs`), and in Rust a
radius can be a named variable (`docs/GUIDE.md` §3.2, the `plate_param`
model). From Python only a polygon's points can be:

- `circle`, `circle_split` and `rectangle` take `Length`s
  (`crates/pncad-py/pncad.pyi:1866-1877`), and so do the steps of a path;
- a formula cannot be written into the slot afterwards either, since
  `slot_from_text` refuses the word `profile`
  (`python-slot-words-stop-short-of-a-step-index`).

So the guide's own parametric model cannot be written in Python, and
the guide says so with a *Not yet*. By reading; not run.

**Done when** the two-hole plate of guide §3.2, both radii reading
`hole_r`, is written in Python and follows an edit of it.

## Closed

`circle`, `circle_split` and `rectangle` take a `Var` or a `Formula`
wherever they take a length or an angle (`crates/pncad-py/src/py/path.rs`).
Written in `Length`s and `Angle`s a loop is drawn by the kernel where it
is called, as before. With a formula among its arguments it is the
document's own `LoopProgram::Circle`, `CircleSplit` or `Rectangle`, drawn
when the document evaluates it; its step handle is
`AuthoredStep::of_program`, and `vertex_count` raises, as nothing is drawn
yet. `Node.profile` checks every loop's arguments against their slots
(`Node::check_slots`), so a wrong dimension names the loop by its place.
The guide's §3.2 *Not yet* became a Python block of the plate.

Pinned by `crates/pncad-py/tests/test_variables.py`,
`TestALoopFollowsAParameter`: the two-hole plate, one radius given the
`Var` and one a formula naming `hole_r`, reads the volume of
`hole_r = 0.25` and, after `define_var` to `0.4`, that of both holes
grown; and a hole radius written as an angle refuses
`slot_dimension_mismatch` naming loop 1.

The path-step half needs a façade design choice (the lattice draws each
verb as it is called), shared with `python-writes-each-k-around-a-loop-or-a-run`,
and is `python-writes-no-formula-into-a-path-step` (`design: true`). The
slot-word half of `python-slot-words-stop-short-of-a-step-index` did not
fall out of this change and stays open.

Sweep: every `.pyi` and `src/py/*.rs` parameter typed `Length` or
`Angle` rather than a slot argument. Hits: the three complete-loop forms
(fixed here); the PATHS lattice verbs and arc specs (the new row); `Frame`
constructors, `Ray`, `corner_frame`'s picked points, and read-backs
(values by nature, not document slots: no change).
