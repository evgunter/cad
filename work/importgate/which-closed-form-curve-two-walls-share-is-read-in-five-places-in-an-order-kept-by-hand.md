---
id: which-closed-form-curve-two-walls-share-is-read-in-five-places-in-an-order-kept-by-hand
kind: issue
title: Which closed-form curve two walls share is read by six functions, and import asks them in an order kept by hand
status: open
opened: 2026-12-24
priority: P1
cost: H
---


Found by the review of PR 10552 (`review/PR-10552/report.md`, S1 and S2, on
`importgate/review-polygon-bends`), and seen before it in PR 10476's.

P1: two implementations of one question, which each new pair of kinds adds
to.

## What

Six functions of `geom-brep` answer one question: which closed-form curve do
these two walls share near here, and is it a tangency or one component of a
crossing? They are `tangent_locus`, `coaxial_tangent_circle_by` (two functions
once PR 10471 lands), `shared_section_circle`, and, with PRs 10476 and 10552,
`crossing_section_circles`, `shared_ruling` and `coaxial_cones_circle`.

Each reads some pairs of kinds. Import
(`crates/step-import/src/build.rs`: `tangent`, `analytic_pair`,
`read_section`) keeps their order in nested matches, and that no pair is of
two kinds at once is said in prose.

Both PRs' reviews found a fault of that order:

- a reading that is asked first and is undecided refused an edge that a later
  one would have served (PR 10476, a ball beside a ring, once PR 10265 is in);
- a ruling read tangent at the file's band returned before the crossing at
  the run's band was asked, so files that imported stopped importing
  (PR 10552);
- a ball on a bend is answered by `shared_section_circle` and undecided by
  `crossing_section_circles`, whichever is asked first.

A plane's tangent ruling also has two homes, by whether its partner is a
cylinder (`tangent_locus`) or a cone (`shared_ruling`). The second keeps the
promise of a side as well, and the readers of the first (`topo`'s census, the
glue door, the Boolean) go without it.

## A direction, not a ruling

One function over the pair of kinds, matched exhaustively, that returns the
curve with what it is: a tangency that gives a side, a tangency that gives
none, or one component of a crossing. Import and the Boolean then each choose
by that tag, and a new pair cannot be added in one place only. An undecided
candidate is returned beside the others, and does not end the search.

## Done when

One place says which closed-form curves a pair of kinds can share. Import's
order among readings is gone, or is the tag's. The three faults above cannot
be written.
