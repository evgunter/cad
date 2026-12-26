---
id: an-overconstrained-refusal-says-what-each-mate-fixes-and-names-the-one-mate
kind: issue
title: mate: the overconstrained refusal does not say which freedoms are fixed twice, that one richer mate says both, or which assertion it advises
status: open
opened: 2026-12-22
priority: P2
cost: M
refs: [an-overconstrained-mate-refusal-names-no-way-out]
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

## Merged from `an-overconstrained-mates-recourse-names-an-assertion-and-carries-none` (2026-12-24, tracker clean-up)

`OVERCONSTRAINED_RECOURSE` (`crates/editor-core/src/mate.rs`) ends "where the two copies also meet, an assertion says so", and nothing in the fault says which assertion: no measure, no cells. DESIGN `[one-way.places]` ("A refusal's recourse") says a failure carries as data what its recourse determines.

The shape to copy is `editor_core::Quieting`: the measure, its two references, `= 0`, and the edits that author it. Where the dropped mate held a contact that the rest of the bundle leaves, the fault carries the claim that says it and the sentence is rendered from it. Where the kernel cannot state one, the clause goes.

Not checked: whether the mate layer can name the two cells where it refuses.

## 2026-12-25 — the one mate is named (PR 11087)

The fault carries `finer`, the kind of the one mate and the order that the
mates are taken in, and the recourse begins with it: "where they cross, write
one flag mate in their place, each side constraint 1's plane cut by
constraint 2's plane". Python reads `finer_kind` and `finer_order`, and
`Doc.finer_mate` writes the mate.

Left: which freedom is fixed twice, two mates that contradict, and the
assertion that the recourse advises.

Of the two that contradict, `Doc.finer_mate` and the kernel's `finer_mate`
measure the pair, and say that they face opposite ways, that an axis is not
square to the plane, or that no copy holds both (`mate::NoFinerMate`). The
refusal itself is the edit door's, which reads no geometry, so it states its
condition ("where the axis is square to the plane") and does not check it.

Owed as well: where the bundle leaves a freedom beside the one mate, the
refusal says that a slide or a spin is left, and not which value to write for
it (`Coord.slide()` beside a flag mate, `Coord.spin()` beside a pivot).
