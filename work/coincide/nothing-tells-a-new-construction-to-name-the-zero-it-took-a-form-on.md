---
id: nothing-tells-a-new-construction-to-name-the-zero-it-took-a-form-on
kind: issue
title: Nothing tells a new construction to name the Zero it chose a form on
status: open
opened: 2026-12-23
priority: P3
cost: M
---

`[coincidence.structural]` in `docs/DESIGN.md` asks a proof to answer for
every Zero that gave a form it reads. The means is a call the construction
makes by hand, `geom_core::scalar_map::resting_on(&form, zero)`, and
`decide` returns a bare `Sign`, so a new construction that takes a closed
form on `Sign::Zero` and forgets the call compiles, passes every gate, and
lets the door prove what is false. A function that answers a `bool` for the
Zero hides it one step further: a run of two arcs swept into one cylinder,
and an offset's held edge, were both missed by a sweep that read every
decided Zero, because the margin was dropped where the `bool` was made.

Two ways, neither weighed:

- the type: a decision whose Zero hands back a value that has to be spent,
  on a form (`resting_on`) or on a refusal, before the form can be stated;
- a gate: every `Sign::Zero` arm that builds a surface, curve or point
  carries a mark or a line saying which other answer refuses.

A cheap form was looked for and not found: most of the decided Zeros in the
six crates choose cells, refuse, or are read for a sign, and a gate that
cannot tell them apart asks each for a line.
