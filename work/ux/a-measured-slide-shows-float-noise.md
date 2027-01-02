---
id: a-measured-slide-shows-float-noise
kind: issue
title: A slide the placement editor measures shows its number with float noise (-0.045000000000000005 m)
status: open
opened: 2026-12-26
priority: P2
cost: E
---

## What

A freedom that nobody typed a number on is measured where the copy stands, and
its field shows the measure at full precision: `-0.045000000000000005 m`,
`0.02725928396160554 m` (`PlacementEditor::proposal`, `ValueFrom::Measured`,
through `editor_core::mate::seat::number`). It is so for every change of a
placement's mates, the first one's too. A number that was typed is kept as it
was typed where the measure is within rounding of it (`placement::ROUNDING`).

`work/ux/a-placed-step-shows-float-noise.md` is the same thing in the profile
editor, which was closed by rounding the number where the rounded one builds.

## Done when

- A measured slide or spin reads as a number that a person would have typed,
  wherever the copy then stands where it stood, to the document's tolerance.
