---
id: a-bend-too-tight-for-its-section-reads-as-an-arc-off-the-path
kind: issue
title: A path sweep's refusal does not make clear what is wrong: a bend too tight for its section is told as an arc that starts off the path
status: closed
opened: 2026-12-29
priority: P1
cost: E
closed: 2027-01-02
pr: 12551
branch: ux/tight-bend-refusal
---

## What Ev met

In ordinary use of the viewer (Ev, in chat, 2026-12-29), a sweep was refused
with this, and it was not clear what was wrong:

> Sweep 1 failed: the path sweep refused: the arc of leg 1 is drawn with a
> radius of 0.00625 m, but it starts off the path's direction there, within the
> tolerance, and is so short that the section turns at a radius of 0.00625 m to
> follow the path, and it reaches 0.0225 m toward the inside of the bend.
> Recourse: start the arc along the path's direction, or make the section
> smaller

## What it most likely meant

The section reaches 22.5 mm toward the inside of a bend whose radius is
6.25 mm, so the bend is too tight for it. There is a plainer sentence for that,
in the same function (`PathSweepRefusal::write_bend`,
`crates/editor-core/src/eval/mod.rs`): "the arc of leg 1 bends too tightly for
the section".

The two radii quoted are the same number, which is the sign of
`work/pydoor/a-bends-own-radius-is-told-as-a-second-one-by-a-rounding.md`: the
arc's own radius, a rounding off itself, is taken for a second one, and the
wrong sentence is chosen. Read from the message and that row; the document that
raised it has not been replayed.

## What made it unclear

- **It names the wrong fault, and its first recourse cannot help**: the arc
  most likely does start along the path.
- **The comparison that matters is never stated.** 22.5 mm of section against
  6.25 mm of radius is the whole fault, and the two numbers stand apart, with
  nothing to say that the second must be the greater.
- **It is one long sentence in the kernel's terms**: "leg 1", "within the
  tolerance", "reaches toward the inside of the bend".

## Done when

- The PYDOOR row is closed, so this case gets the plainer sentence.
- The sentence that a person then reads for a bend too tight says first that
  the bend is too tight for the section, and by which two numbers. The
  "starts off the path" sentence, where it is true, is as plain.
- Driven in the viewer: a path with a 6.25 mm arc under a section that reaches
  22.5 mm.

**Band.** P1: a GUI defect that Ev reported.

## Closed (2027-01-02)

- The PYDOOR row is closed with it: a turned radius whose ratio to the
  drawn one spells as 1, or that spells as the drawn one in the reader's
  notation, is not told (`path_refusal`, `PathSweepRefusal::write_bend`).
- A bend too tight now reads: "the arc of leg 1 bends too tightly for the
  section: the section reaches 0.0225 m toward the inside of the bend, past
  the arc's radius of 0.00625 m. Recourse: give the arc a radius greater
  than that reach, or make the section smaller". The fault comes first, and
  "past" says which number must be the greater, and the two are told as a
  pair, at the figures at which they read in that order.
- Where the arc does start off the path, the sentence leads with the fault
  too: "the arc of leg 1 turns the section too tightly: it starts off the
  path's direction, within the tolerance, and is so short that the section
  follows the path at a radius of …, not the arc's …, and reaches … toward
  the inside of that turn".
- Driven: `sweep_authoring::driven::a_bends_radius_is_typed_where_the_press_leaves_the_keyboard`,
  a 2 mm bend under a section that reaches 5 mm, which met the same
  rounding. "leg 1" stays: it is the path's own word for the step.
