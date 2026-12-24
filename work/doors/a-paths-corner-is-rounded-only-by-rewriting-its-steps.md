---
id: a-paths-corner-is-rounded-only-by-rewriting-its-steps
kind: issue
title: viewer: a drawn corner is rounded only by rewriting the steps on both sides of it
status: open
opened: 2026-12-24
priority: P1
cost: H
design: true
refs: [adding-a-path-step-breaks-the-profile, the-viewer-has-no-sketcher]
---


Found by driving the sweep tool as somebody new to it
(`doors/author-a-sweep`, 2026-12-24).

**What happens.** Since PR 10516 `Add step` goes on along a path's
heading by a length, and after `continue smoothly` it writes a quarter
turn of radius 20 mm. So a path that is bent by presses alone sweeps a
default rectangle or circle, and an edit of an earlier leg carries the
later ones along. A corner that a person writes is still refused: with
`turn by`, or a `line to` aside, a profile centred on its origin reaches
across that corner's axis. The refusal names `continue smoothly`, `arc`
and `fillet corner`, which the editor's menu has there, and no control
puts one in. `line to` ends on the corner itself, and a fillet is written
between two sides that are bound and not ended. So by hand the row before
the corner becomes `head at angle`, a `fillet corner` goes in after it,
and the row after it becomes a heading and `end fillet side at`.

**What would help**: a door on the corner, in the step's menu and as the
refusal's offer (`crate::recourse`, beside `DeclareCusp`, whose act edits
the same program): *round this corner*, with a radius to type. It serves
a profile as much as a path. What it writes is the design question. The
steps above lose the corner's own point, which the person wrote and an
expression may drive.

**The bend has no button of its own**: after a leg it is `Add step`, the
verb menu, `continue smoothly`, and `Add step` again.
