---
id: a-resolutions-walk-refines-every-face-before-it-reads-one-with-no-width
kind: issue
title: A resolution's walk refines every face to exhaustion before it reads that one face's enclosure has no width to meter
status: open
opened: 2026-12-23
priority: P3
cost: E
---


(Left open by
`work/sectarms/a-trimmed-faces-round-cost-does-not-count-its-images-own-knots.md`.)

## What

`topo::props::resolution_stop` (`crates/topo/src/props.rs`) reads a face
whose kept enclosure has no width to meter (`FaceRun::width_len` refuses)
only once the walk is exhausted. Such a face fails the whole surface's
width too, so until then the walk refines every other face as far as its
budget goes, and then returns the refusal it could have returned first.
`work/sectarms/a-trimmed-faces-round-cost-does-not-count-its-images-own-knots.md`
records one census cell that walked for over an hour before it.

A later round of that same face may give it a width, so the refusal is
not final at the first reading: what is wasted is the other faces'
refinement, not that face's.

## Owed

The walk refines a face with no width before any other, and stops on it
as soon as it can refine no further; with a row that counts the work
units of a body holding one such face.
