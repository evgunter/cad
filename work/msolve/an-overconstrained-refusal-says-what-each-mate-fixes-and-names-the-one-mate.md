---
id: an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate
kind: issue
title: mate: the overconstrained refusal does not say which freedoms are fixed twice, nor that one richer mate says both
status: open
opened: 2026-12-22
priority: P2
cost: M
refs: [an-overconstrained-mate-refusal-names-no-way-out, an-overconstrained-mates-recourse-names-an-assertion-and-carries-none]
---


## Finding

`MateFault::Overconstrained` (`crates/editor-core/src/mate.rs`) carries
the constraints whose equations the rest already fix and how many
freedoms the bundle leaves. Its sentence says "each of constraints 1, 2
fixes an equation the rest of its bundle already fixes", then
`OVERCONSTRAINED_RECOURSE`: delete one, write what it held as a value.
Two things a person needs are missing:

- **Which freedom is fixed twice.** For an axis mate and a plane mate on
  faces square to it, it is the direction: both turn the copy's axis onto
  the target's. The subgroup algebra that refuses the bundle knows this
  (`crates/editor-core/src/mate/solve.rs`, `overconstrained`), and the
  fault drops it.
- **That one mate says both.** The common case, coaxial and butted, is
  one frame mate. The recourse offers only a deletion, which gives up
  half of what was asked.

## What it should say

Something of the shape: "constraints 1 and 2 both fix the direction of
the copy's axis; one frame mate, through the axis and a corner of the
face, holds what the two hold together", with the doubly fixed freedoms
carried by the fault as data. The clause about a frame mate holds only
where the two agree, which measuring decides and the edit door does not
do, so it may have to read "where they agree".

The placement editor already offers that frame mate as a button
(`crates/viewer/src/one_mate.rs`). With the freedoms in the fault, the
viewer could draw them
(`the-freedoms-each-mate-row-fixes-are-not-drawn-on-the-copy`) without
deriving them again.

## 2026-12-23 — a pair that contradicts gets the same words (a drive, UX)

Driven in the viewer on main `42c927aa7`. A bracket's foot is mated to a
plate's top, and then its upright leg's face to the same top. The two cannot
both hold. The refusal is word for word the one for two mates that agree:
"each of constraints 1, 2 fixes an equation the rest of its bundle already
fixes … Recourse: delete one of the named constraints, and write what it held
that the rest leave as a value".

A person who picked the wrong face is told that the second mate repeats the
first, and not that it fights it. The everyday case is
`work/ux/a-new-mates-default-sense-contradicts-the-mate-before-it.md`, where
only the sense is wrong. If the fault carried what each mate fixes, whoever
measures the pair could say which of the two it is.
