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

**What happens.** `Add step` goes straight on in a path since PR 10516, and
the refusal names the steps that the editor's menu has. So the first pipe
that a person draws is built, and one that they turn with an arc is too.
A corner that a person writes is still refused: turn a `line to` aside,
and a profile centred on its origin reaches across that corner's axis.
There is no control that rounds it. `line to` ends on the corner itself,
and a fillet is written between two sides that are bound and not ended.
So by hand the row before the corner becomes `head at angle`, a `fillet
corner` goes in after it, and the row after it becomes a heading and
`end fillet side at`.

**What would help**: a door on the corner, in the step's menu and as the
refusal's offer (`crate::recourse`, beside `DeclareCusp`, whose act edits
the same program): *round this corner*, with a radius to type. It serves
a profile as much as a path. What it writes is the design question. The
steps above lose the corner's own point, which the person wrote and an
expression may drive.

**The way in is still three presses**: after a leg, an arc is `continue
smoothly`, `Add step` (which opens no verb there), `pick a verb` and
`tangent arc to`.
