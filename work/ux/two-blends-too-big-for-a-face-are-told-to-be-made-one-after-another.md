---
id: two-blends-too-big-for-a-face-are-told-to-be-made-one-after-another
kind: issue
title: a fillet too big for two edges of one face is told first to be made as two blends, which fails too, and states no size that builds
status: closed
opened: 2026-12-23
priority: P2
cost: M
branch: ux/blend-size
closed: 2026-12-24
pr: 10309
---


## Finding

Driven at 1280×800 on main `0561d22df` (exploratory drive 3), from a fresh start each time, and replayed with the same result on `4e28e7d0e`.

An 80 × 50 × 6 mm plate, a fillet on two vertical edges of one short side,
40 mm:

> the two blends' setbacks, 80 mm together, do not fit in the 50 mm between
> this face's edges
> split the request into blends made one after another
> radius…
> enlarge the face, or move the face the band reaches clear of it

Following the first remedy: a 40 mm fillet on the first edge builds, and
one on the second fails with "a 40 mm blend does not fit in the 10 mm
between this face's edges", and "9.99 mm builds". No order of two 40 mm
bands fits in 50 mm. Nothing in the first refusal says that a smaller size
is the answer, where the second gives the number.

## Where it comes from

`BlendError::story` (`crates/sweep/src/blend/mod.rs`) puts
`BlendLever::Split` first whenever the two setbacks are two chains', and
gives `BlendLever::Size` no size there. Its comment says that metering one
after the other "is the lever that answers that case", which holds only
where the second fits in what the first leaves.
`a-clearance-refusal-with-an-unscaled-pair-states-no-size` is the
neighbouring gap: a pair that hands the search no candidate.

## What would close it

The split is offered only where it can work, and otherwise the size comes
first, with the size that builds (here 25 mm less the clearance).

## Band

P2: rounding both corners of an end too much is an ordinary first mistake,
the number in the first line lets a person work it out, and following the
first remedy costs a second failure.

## Closed (2026-12-24)

PR 10309. A blend too big for its face states a size that was built (24.9 mm on this plate), and offers the split only where the split was built too. On this plate it is not offered.
