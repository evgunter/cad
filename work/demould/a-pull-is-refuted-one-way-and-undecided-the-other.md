---
id: a-pull-is-refuted-one-way-and-undecided-the-other
kind: issue
title: releases_along can refute a body along a pull and leave the reversed pull undecided
status: open
opened: 2026-12-27
priority: P3
cost: M
parent: a-body-is-certified-to-release-along-a-pull-direction
---

Reversing the pull changes nothing of whether a body releases (DR6). It
can change what `topo::releases_along` (`crates/topo/src/release.rs`) says:
refuted along a pull, and `Release::NotDecided` against it. No answer was
wrong. Lines are sought from the face that the pull leaves by, so the two
ways try different lines, and one that decides on `f64` may be too wide on
intervals.

- A ring of 3 by 0.1 whose axis leans by 0.28 off the pull, and square to
  the pull a disc of radius 2.85, 1.5 along it. On intervals at ε = 1e-9 it
  is refuted against the pull and undecided along it. So it is with a disc
  of 2.82 or 2.84, and from 2.86 to 2.89 it is refuted both ways. On `f64`
  each is refuted both ways.
- Of drawn parts one, on intervals at ε = 1.37e-12: draw 15 of kind 1 at
  `SEED=41` in `review_rounds_probes.rs`, on the branch
  `newverbs/review-rounds-probes`.

The rows of `crates/sweep/tests/a_body_releases_along_a_pull.rs` ask both
ways and hold the two answers to each other, so a part that is a row does
not do this. It is P3: what is lost is an answer, never its truth.

## Owed

Where the search along a pull finds nothing, the lines that the reversed
pull tries, taken backward: a line that refutes the one refutes the other.

## What would profit from it

A document's claim that a body releases
(`work/newverbs/a-document-claims-release-and-least-draft.md`) is asked
along the pull alone. One that is left undecided here could be answered
by the same claim of the flipped pull, which an author can write today.
The viewer's assertion tool does not ask which way a pull runs, so there
nobody is told to try.
