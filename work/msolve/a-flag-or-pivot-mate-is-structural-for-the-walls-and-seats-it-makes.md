---
id: a-flag-or-pivot-mate-is-structural-for-the-walls-and-seats-it-makes
kind: unit
title: a flag or a pivot mate states what its cells' planes, axes and walls are, so a flush seat and a seated bolt carry no finding
status: open
opened: 2026-12-24
priority: P1
cost: H
refs: [a-seated-pin-written-as-an-axis-and-a-number-is-a-finding]
---


## What

Split from `flag-and-pivot-pose-kinds`, whose kernel half builds the two
kinds, their reads, their mates and their values. What is left is the
first rung (`docs/DESIGN.md` `[coincidence.structural]`): a mate states
that the two poses it equates are one construction, "so a wall each part
builds through the edge of a mated flag is one construction read over
both".

Today `coincide/stated.rs` keys a flag or a pivot as itself, so a mate of
two flags equates the two flags and says nothing of what each is made of.
A bottom seated on a top by a plane mate is structural; the same seat by a
flag mate is not yet.

## Owed

- A flag mate states its two faces' planes one, opposed where the flags
  are turned over, and the walls each part builds through the flag's edge
  one, read through each part's own construction.
- A pivot mate states its two axes one, and the plane each rim lies in
  across its axis.
- A flag cut from two planes states those two planes.

## Rows

Each through the document door, as a user writes it.

- a flush seat by a flag mate has no finding;
- a bolt pivot-mated to a hole has no finding: the coaxial fit and the
  head's seat are both the mate's;
- a drafted wall through a mated flag's edge gives no flush pair.

## The two walls' angles (2026-12-24, PR 10787)

The composition proves the flush pair only where both parts build their
walls at one angle to the flag *by construction*. Two walls whose angles
are equal at today's values alone (90 degrees typed in one part, a
variable that happens to be 90 degrees in the other) are a finding. It
needs a row of its own beside the drafted wall's.
