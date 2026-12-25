---
id: three-assemblies-refuse-past-their-uncertainties
kind: issue
title: three Creo and Pro/ENGINEER assemblies refuse at their own declared uncertainties, which are nearly as large as their small features
status: open
opened: 2026-12-23
priority: P2
cost: H
design: true
refs: [an-assembly-whose-parts-declare-different-uncertainties-refuses]
---

Read part by part at their own uncertainties, the three files of
`an-assembly-whose-parts-declare-different-uncertainties-refuses` refuse
next at:

- **Framework's hinge**, `#479`: a circle of radius 0.2 mm, in a part that
  itself declares 27.3 µm. Ten times that is past the radius, so the radius
  is not told from zero.
- **Framework's expansion card**, `#5179`: a snap relation 12.6 µm off, in a
  part that declares 4.47 µm. Until PR 10209 it refused earlier, at `#1008`:
  two records 10 µm apart, in a part that declares 3.95 µm. Their faces share
  no edge, so they now stay two records.
- **NIST's `vaccase_asm_solid.stp`**, `#5275`: two records 0.635 mm apart,
  in a part that declares 0.13 mm.

So in each the declared uncertainty, or the band up to ten times it, reaches
the size of a real feature. A caller's smaller ε_in gets past these and
refuses elsewhere: at 3e-6 m and 6e-7 m the hinge stops at a C⁰ knot split
on face `#4789`, and at 1e-7 m on two planes that do not cross; at 6e-7 m
the card stops on an edge off its surfaces (`#4937`); NIST's stops on a
representation its placements do not cover (`#4120`) at 1e-7 to 3e-5 m.

Framework's two are committed under
`crates/step-import/tests/fixtures/wild/framework/`, pinned to these refusals.

## To decide

Whether these writers' value means what D7 takes it to mean. It may be the
modeller's own accuracy setting, scaled by the part's size, and not how far
apart its surfaces stand; that is a guess from the numbers and not checked.
If so, the import could measure how closely the file's edges sit on their
surfaces and advise an ε_in, or report that the declared one hides a feature.
