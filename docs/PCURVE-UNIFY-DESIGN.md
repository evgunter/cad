# One form for chart curves (PCURVE-UNIFY-DESIGN)

Ratified (Ev, PR 514; the scaffold's fence restated by Ev, 2026-08-27).
An edge's description is DESIGN `[edges]`; how the chart image is stored
and certified is `crates/geom-brep/README.md`, "Pcurves". This page is
why the description has one form and the certificates several.

## U2 — One description, several certification lanes

A locus one chart defines (a seam, an iso-line, a split on one surface)
is stated one way: **(surface, `Pcurve`)**. Were each lane of evidence a
kind of description, every new lane would add an arm at every site that
dispatches on descriptions.

`Pcurve` itself keeps its exact variants, because an exact variant buys
a whole-domain bound from a fact a general curve does not have: a closed
form shares the carrier's own basis, and an iso-line *is* a control row
of the net. One general curve for all of them would trade certificates
that cannot be wrong for sampled ones. So the variants say how an image
is known, not what the edge is:

- **exact** where the image has a closed form;
- **projected**, on an analytic chart, where it has none: the carrier's
  own projection onto the chart;
- **`General`**, a curve in UV that the description states;
- **`Fitted`**, a fit to measured feet. It is a proposal (geom-core
  DL5.2), held as its door admitted it, and carries no values at a dual
  (DL5.3).

The last two are certified to the same grade, by measurement, and differ
in what may be assumed without measuring.

Three things follow:

- **The carrier stays primary.** This unifies descriptions, not the
  primary geometry.
- **A planar face stores no pcurve.** Its image is derived on demand,
  through one door (CURVED-DESIGN C4).
- **`MappedCurve` is an authority record (Q3)**, not a geometry class:
  it says which sketch entity is the source of truth. It is kernel data
  beside the edge, because the doors that carry a declaration along (a
  split, an offset, a motion) read it and the kernel cannot see the
  naming layer. No rule about a description reads it.

**(Q2)** `MappedCurve` serves as a description in one place: while a
construction runs, before the surfaces an edge lies on exist
(`Scaffold`). The fence is transience, so tier 3 refuses it at rest.
