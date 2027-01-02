---
id: a-copy-of-a-body-that-has-no-value-is-drawn-nowhere
kind: issue
title: When a body fails, its copies disappear from the picture, and what stands in for it is drawn at the origin
status: open
opened: 2026-12-24
priority: P2
---

## What a person sees

A plate with 36 holes and three placed copies of it. When the plate's
subtract fails, the three copies vanish, and the plate's inputs, a slab
and 36 pegs, are drawn once at the origin, where nothing stood before.
Everything placed downstream of a failed body leaves the scene the same
way, so one failure in a part empties an assembly of it.

The picture is `scratch-pictures/held-or-inputs.png` on
`ux/pictures-held` (5f3aa0388d), bottom row: the last panel is what the
app draws today for a failed subtract.

## Why

GQ2 (`crates/viewer/GUI-DESIGN.md`) draws the *input* of a node with no
value, and an input is drawn where it stands itself. A placed copy's
input is the body that it copies, and that has no value either, so the
rule reaches past it to the subtract's own inputs, once.

## What done looks like

A stand-in follows the placement where the placement is known without
the body: each copy of a body with no value shows that body's stand-in
at the copy's own place, marked, and is said there. A mate reads faces
of the body, so a copy that is placed by one may have no place of its
own: say what is drawn then.

## Read 2026-12-26 (nothing run)

What would have to change for a stand-in to stand at a copy's place? The
picture's own type. `Picture::before` (`crates/viewer/src/world.rs`) pushes a
`StandIn` of a node, which of its bodies, and the reader; none of the three is
a place. A failed subtract's inputs are therefore drawn once, where they stand,
and a copy's `StandIn` names the subtract, which has no value to draw.
The way from a copy to its body is there (`copy_source`, same file).
`Picture::before` takes the document and a `RunStanding`, which tells it which
nodes lack a value and not where a copy stands. So the place has to come from
the evaluation, or be worked out from the copy's bundle, and a drawing has to
carry it. The pick index draws by node and body too (`PickIndex::stands_in_for`),
so three copies of one input would need telling apart there as well.
