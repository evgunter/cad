---
id: python-writes-no-formula-into-a-path-step
kind: issue
title: Python cannot write a path step that follows a parameter: the PATHS lattice draws each verb as it is called, so it takes numbers, not formulas
status: open
opened: 2026-12-23
priority: P2
cost: M
design: true
refs: [python-writes-no-formula-into-a-circle-or-a-path-step, python-writes-each-k-around-a-loop-or-a-run, python-slot-words-stop-short-of-a-step-index]
---

The path-step half of
`python-writes-no-formula-into-a-circle-or-a-path-step`, split off when
its circle half landed (the complete-loop forms `circle`, `circle_split`
and `rectangle` now take a `Var` or a `Formula`).

## Census

Every verb of the Python PATHS lattice (`crates/pncad-py/src/py/path.rs`,
stubs in `crates/pncad-py/pncad.pyi` from `class Bulge` to
`class PathDirected`) takes numbers: `Length` for a point, a length and a
radius (`at`, `to`, `line`, `line_to`, `arc_onto`, `tangent_arc_to`,
`fillet`, every radius of `fillet_arc`, `arc_fillet`, `arc_fillet_arc`),
`Angle` for `angle` and `turn`, `float` for `toward` and `Bulge`, and the
arc specs `Via`, `Center`, `Radius`, `Sweep` and `ArcLen` the same. Each
verb clones its kernel `profile::PartialPath<f64>` and calls the same
Rust method, so it is drawn, and refuses, where it is called; the loop
reaches the document by `LoopProgram::from_recorded`, as literals. A
formula that reads a document variable has no value there, so the
lattice cannot take one. The document's `ProgramStep<Formula>` holds a
formula at every one of these roles; Rust writes one directly.

The one Python door that writes a chain step as a formula is
`pncad.Chain` (`crates/pncad-py/src/py/trace.rs`, over
`pncad::trace::Chain`), whose vocabulary is `at`, `angle`, `toward`,
`line`, `line_to`, `continue_to`, `arc_about` and `along_trace`, and
which only `Node.drawn_profile` and `Doc.draw_on_face` take.

## Options

1. **A written state in the lattice.** Each verb takes `_LengthArg`;
   while every argument is a value it draws as now, and the first
   formula turns the chain into a written program that later verbs
   append to, drawn and refused at `evaluate`. The lattice keeps one
   vocabulary, and loses its call-site refusals past the first formula.
2. **The document-layer chain for parametric steps.** `Node.profile` and
   `Node.path` also take a `Chain`, and `pncad::trace::Chain` grows the
   PATHS verbs it lacks (the fillets and the arc modes). The lattice
   stays numeric; a parametric loop is written in the document's
   vocabulary, as Rust writes it.
3. **A façade builder generic over the argument.** The façade offers one
   program builder whose arguments are `f64` or `Formula`, and the
   Python lattice is bound over it, drawing eagerly only where every
   argument is a value.

`python-writes-each-k-around-a-loop-or-a-run` meets the same fork (its
"Check first": Python builds kernel paths, not programs), so one design
should serve both. Its hazard holds here too: a written step's handle is
`AuthoredStep::of_program`, never `AuthoredStep::after` of a recording.
The slot-word half (`python-slot-words-stop-short-of-a-step-index`) is
independent: it writes a formula into a step after the profile exists.

**Done when** a Python profile whose path step (a line's length, a
fillet's radius) reads a document parameter follows an edit of it.
