---
id: sketching
kind: program
title: SKETCHING — how a person draws a sketch by constraints and dimensions, and what solves it
status: ready
opened: 2026-12-23
group: kernel/sketch
prefix: sketching/
tag: (SKETCHING orchestrator)
paths: [crates/viewer/src/sketch.rs, docs/PATHS-DESIGN.md]
keep_out: [the profile lattice and its editor belong to PROFILE SMOOTH SELFREF FACELOOP and REPEAT and to the viewer programs - this track decides what a constrained sketch is and touches their files only once that is ruled, docs/PATHS-DESIGN.md is a RATIFIED page]
---

**A person cannot sketch by constraints.** A profile is a chain of steps
with typed numbers. No sketch holds "these two are parallel", "this is
tangent", "this is 20 mm", with the rest solved. `docs/DESIGN.md` names
the solver as open (`[open.sketch-solver]`) and the interactive sketcher
as the largest single item of the GUI (Band 2).

This track holds one row, the design. Its builds are cut from the answer.

Charter and order: `work/sketching/plan.md`; narrative in `work/sketching/log.md`.
