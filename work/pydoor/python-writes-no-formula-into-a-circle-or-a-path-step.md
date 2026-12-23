---
id: python-writes-no-formula-into-a-circle-or-a-path-step
kind: issue
title: Python cannot write a profile whose circle or path step follows a parameter: the authoring calls take numbers, not formulas
status: open
opened: 2026-12-23
priority: P1
cost: M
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
