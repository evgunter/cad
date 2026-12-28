---
id: a-restated-sketch-line-takes-the-quotient-arm-where-its-profile-proved-an-axis
kind: issue
title: A sketch line restated from two moved ends takes the chord's quotient arm, so a line its profile minted on an exact axis loses that axis at Interval and Sym
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Filed by BOXFINISH's line-edge lane (PR 9641, item 10 of its fix
list), by reading. The class is
`a-door-reading-the-minted-axis-loses-identities-with-quotient-minted-partners`
(closed).

## Finding

`geom_brep::SketchLine::through(a, b)` mints its stride from the chord
by one read (`UnitVec2::chord(b − a)`), always the quotient arm. A
profile's own mint (`profile`'s `seg::mint_stride`) proves an axis as
an expression and writes the exact axis, with the other component
signed by the axis's literal sense. Three doors restate a placed line
through `through`, from its moved ends:

- `topo::offset_axial::reauthor` (the line arm);
- `topo::replace_face::move_mapped_endpoint`, from `plan_reanchors`;
- `topo::replace_face::move_mapped_endpoint`, from `read_ends`.

A line its profile laid on an exact axis comes out of each of these
holding the chord's quotient. At `f64` the chord of an axis vector
reads the axis exactly, so nothing changes. At `Interval` the director
is a box a few roundings wide around the axis instead of the literal.
At `Sym` it is `d/√(d²)`, which folds to the axis only under a rule. So
a moved axis-aligned line's description no longer shares identities
with an axis-minted partner. That is the same loss the closed row
fixed for the carrier.

## What would close it

A `through` that proves an axis as the profile mint does, from the
same expression test, so that a chord along an axis reads the literal
axis at every scalar. Or the restating doors keep the old line's
director wherever the move is along it. Either is one door's change,
plus a `Sym<Interval>` row with a moved axis line.
