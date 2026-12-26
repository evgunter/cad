---
id: a-flag-or-pivot-mate-is-structural-for-the-walls-and-seats-it-makes
kind: unit
title: a flag or a pivot mate states what its cells' planes, axes and walls are, so a flush seat and a seated bolt carry no finding
status: closed
opened: 2026-12-24
closed: 2026-12-25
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

## Closed (2026-12-25)

A flag's plane and a pivot's axis and point are read down to what each was
read off (`coincide/stated.rs`, `pose_at`), so a seat by a flag mate is the
first rung's. What each part builds about its own pose is read off the
replay, in that pose's coordinates and before any placement
(`coincide/mated.rs`), so no operation is described a second time: a wall is
the mate's where the two readings are one as polynomials, and a wall square
at today's value alone is a finding. The rows are in
`crates/editor-core/tests/flag_and_pivot_structural.rs`.

**Two departures from what is owed above.** A flag cut from two planes states
the *first* plane one with the other flag's, and not the second: the second
says where the line and the side are, and a wall on it is read against the
flag like any other. And a flag or a pivot that two mates each write for
themselves, by one definition of the same cells of one copy, is one pose,
which the row did not ask for: without it two blocks on one edge are two
flags, and nothing of them is one but by the base.

**The bolt is quiet in a union and not at rest.** The census has no lane for
a curved seat (`work/atrest/the-census-cannot-record-a-curved-seat-between-two-solids.md`)
and reports that it could not look, so there is no coincidence there for the
mate to prove.

Left, filed: `a-corner-on-a-mated-edge-is-unproven-where-two-parts-are-glued`
and `a-flag-or-pivot-mate-across-a-part-cut-records-no-crossing`.
