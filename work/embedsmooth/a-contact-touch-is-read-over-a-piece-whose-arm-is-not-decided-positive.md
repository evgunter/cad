---
id: a-contact-touch-is-read-over-a-piece-whose-arm-is-not-decided-positive
kind: issue
title: The contact reader reads a touch over a piece whose arm collapses, where D1 gates a touch on an arm decided positive
status: open
opened: 2026-12-21
priority: P2
cost: M
---


## What

D1 reads a wedge's margin `sin θ · r` only through an arm decided
positive. It decides the arm's bound from below first (`"dihedral_arm"`,
`crates/geom-brep/src/dihedral.rs`, `classify_dihedral`'s first-order
read, and the module docs' "The collapsed-arm gate"), because a
collapsed arm maps every angle into the band, and a smooth class read
there is "a definite wrong answer". The contact reader has no such gate.
`classify` in `crates/geom-brep/src/contact.rs` reads a piece as a touch
wherever any factor of its margin is decided within the band. A cone's
ruling factor (`Ruling`, `sine × r(t)/r_far`) is within the band on every
piece short enough beside the apex, whatever the sine.

So a piece that reaches a cone's apex can read a touch at an arm that is
not decided positive. Two things keep this from being a contradiction
today:
- a touch over the whole edge is read only where every piece reads one,
  and pieces away from the apex have a positive arm, so the edge's touch
  agrees with D1 at every interior point;
- an apex piece read as a touch beside crossing pieces makes the edge
  `Mixed`, a refusal.

It is still a deviation from the reconciled fork. Designer A's point 3
(`work/embedsmooth/the-reader-and-d1-read-a-cones-ruling-with-different-arms.md`,
"Fork outcome"; report A at
`/root/.local/share/cad-work/cone-fork/report-A.md`, item 3) asks that no
piece decide a touch unless its arm's bound from below is decided
positive. PR 9695 shipped without it (its body's "Unsure"), and its
review A filed it as MINOR 4.

## Evidence

- A sine identically zero along a ruling into the apex (a plane tangent
  to the cone along it, or the cone's own seam) reads a touch over the
  apex piece. The touch factor is decided at the ruling's exact arm, and
  no arm gate is asked first.
- D1 at the apex itself escalates at `"dihedral_arm"`. So the reader
  decides a class over a stretch that holds a point D1 does not classify.

## Owed

In `classify` (and `record`'s touch), decide a factor's touch only where
its arm's bound from below over the piece is decided positive, under the
predicate `"dihedral_arm"`, as D1 does. A piece that reaches the apex
then stays undecided and halves until it is read one order down there
(C7's end rule), or the edge escalates. The cost is the census of edges
reaching an apex as a touch, which the change can move from a touch to
a refusal.
