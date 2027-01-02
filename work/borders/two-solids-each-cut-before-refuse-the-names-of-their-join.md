---
id: two-solids-each-cut-before-refuse-the-names-of-their-join
kind: issue
title: A bored solid and a post as wide as its bore, each cut before they are joined, refuse the names of their join as a kernel bug
status: open
opened: 2026-12-30
priority: P1
cost: M
---

## What a user meets

A solid with a round bore, and a post that crosses the bore and touches its wall. The
same third solid is cut from each, and the two are then joined. In 5 of the 2,781
answers that the review of PR 12314 gathered, the join refuses its names as a kernel bug:

| Answers | Words |
|---|---|
| 4 | "a piece of a face held as several borders no recorded discard between them" |
| 1 | "one member edge meets no face at a union vertex no seam reaches" |

One scene of them: a disc bored from `z = -0.3` up, with radius 0.5, and a post that
touches the bore on one side alone, slanted by 35 degrees.

Before that PR these joins refused a step earlier, as a contact between two faces that
the join both divided. So no body that built is lost.

P1: a plain verb that sends its author to report a bug, though rarely.

## Why

Not traced. The seeds are 28 and 152 of `rc_fuzz`, in
`review/pr-12314/review_12314.rs` on `doors/one-member-of-a-listed-family-review`; the
form is "each cut, then joined". `a-cut-by-two-parts-of-one-width-refuses-as-a-kernel-bug`
(closed) refused in the first words for a cut, whose fused faces were recorded nowhere.

## Done when

Both seeds' joins are named, alike in both orders of the members, or refuse in words
that name a way round.
