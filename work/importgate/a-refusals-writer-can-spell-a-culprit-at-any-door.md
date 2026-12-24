---
id: a-refusals-writer-can-spell-a-culprit-at-any-door
kind: issue
title: geom-brep/topo: a refusal's writer takes the door as an optional argument, so an arm can write a culprit itself or forget the door
status: open
opened: 2026-12-24
priority: P3
cost: M
---


Found by PR 10231's reviewer (S3, with S9 as evidence).

## What

A refusal is written once, as `write(&self, f, at: Option<ReadAt>)`
(`geom_brep::recourse::Ended`), and the arm itself puts the ending on. So an
arm can write a constant ending, or call a method that takes no door, and
nothing in the types says so. PR 10231 met both: endings that named the kernel
at the import door, and four arms (`EulerOpError`'s three undecided smooth
splits and `MergeCoplanarError::KeptBoundaryOffFace`) whose unreadable-margin
note took no door. What holds the class today is a gate that reads the text
(`scripts/gates/display-payload-only.sh`) and a test over samples
(`at_the_import_door_no_finding_blames_the_kernel`,
`crates/topo/src/validate.rs`), and each is blind where it says so.

The parameter has also become ambient: `Option<ReadAt>` stands in 47
signatures or bindings across geom-brep and topo, and
`ValidationError::particulars` hands it to every classifier in a file of
22,764 lines.

## What would close it

A `write` that returns its words and an ending *kind* (a defect of the
kernel's, a defect stored, a decision's lever, a constant recourse), with the
kind turned into text at the door alone. Then no arm can choose a culprit, and
both the gate's rule 1 and the sample test have nothing left to look for.
