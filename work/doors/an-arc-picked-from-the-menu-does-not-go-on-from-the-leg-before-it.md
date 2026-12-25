---
id: an-arc-picked-from-the-menu-does-not-go-on-from-the-leg-before-it
kind: issue
title: viewer: in a path, an arc picked from the menu should go on from the leg before it, as Add step's does
status: open
opened: 2026-12-25
priority: P2
cost: M
design: true
refs: [a-paths-corner-is-rounded-only-by-rewriting-its-steps]
---

Since PR 10516 **Add step** in a path goes on along the heading by a
length, and after `continue smoothly` by a quarter turn, so an edit to an
earlier leg carries the later ones along. An arc that a person picks from
the verb menu does not, in two cases. Both were found in that PR's review,
by bending a pipe as somebody new to it.

**`arc` in the mode `end` ends at an absolute point.** It holds a target
and nothing else (`ArcData::End { target }`,
`crates/profile/src/path/program.rs`; until PR 10860 this was the verb
`tangent arc to`). When an earlier leg is
lengthened or turned, the arc still ends where it did, so its radius and
its sweep change. A longer first leg folds the bend back through most of a
circle, and the sweep builds with nothing said.

**`arc` straight after a leg is a corner.** The kernel reads an arc that
does not follow `continue smoothly` as a sharp joint, whatever its
numbers. The sweep refuses a default section there, and the way out takes
a person through three refusals.

**What works today**: `continue smoothly`, and then `arc` by radius, side
and sweep. The menu does not say that this pair is the one that follows
the leg before it.

**The question** is what the menu writes for each: the pair with the mode
`sweep`, which holds a radius and an angle, or the step as it is with the
difference said beside it.

**Done when** an arc picked from a path's menu after a leg goes on
smoothly from it at default values, and keeps its bend when an earlier leg
moves.
