---
id: a-chosen-place-and-a-found-value-are-told-apart-by-convention-not-by-type
kind: issue
title: A chosen place and a found value are told apart by which door the caller picks, not by type
status: open
opened: 2026-12-21
priority: P2
cost: M
refs: [the-two-parameter-plates-volume-refuses-on-a-junction-margin-that-is-not-a-number]
---


Filed by the BOXFINISH orchestrator, 2026-12-21, on PR 9653 (`boxfinish/place-node`), from Ev's question there: does the narrowing the reviews forced mean the premise should be revisited? The orchestrator answered no; this row is the part of the narrowing that is real.

## What is there

PR 9653 gives a *place* (DL5.2: a number the code chose to evaluate at) a node of its own, `Real::from_place` (`crates/geom-core/src/real.rs`). A read over a box may take that node at its number, because a chosen number is the same for every member of the box. A value found by iteration (a projection foot, a bisection iterate) stands in for each member's own root, so it must enter as an unknown (`Real::from_computed`, class `found`). E12 says the read door reads nothing through it.

The first head of PR 9653 called eight steps places. The reviews and the fix passes found that five of them hold found values:
- `spline_wall::at_place` (a foot found by projection);
- `Schedule::station` (a bisection iterate);
- `geom::places::at_place` (handed feet and iterates by some callers);
- `spline_trim::refined` (cuts at span ends that may be crossings);
- `dihedral_side::at_place` (a subdivision walk's moving foot).

Each was a caller handing a found value to a door whose name says "place". The author knew the rule. Only review caught the five. The PR's KNOWN GAPS: "which list a new step joins is review's to check, and no tool's". The `found` list and its gate (`WHERE found step … is listed and marks no found site`) check that a listed step marks a site. They do not check that an unlisted step's value was chosen.

## Why it matters

A found value entered as a place is read by the door at its number over the whole box. That is a certified decision about every member, taken at one member's root: the class E12 exists to forbid. Today nothing but a reviewer's reading stops the next step from making the same choice.

## What closes it

The chosen/found split is carried by a type, not by the door a caller picks. For example, a chosen number is built only by constructors that the code's own choices reach: a midpoint or split point of a box, a cell's split, an anchor's middle, a literal. `from_place` takes that type, not a bare `f64`, so a found value cannot become a place without passing a named door whose name says what it asserts. A row: a step that hands an iterate to `from_place` fails to compile (a compile-fail pin), or, if the split cannot be a type cheaply, the gate lists every `from_place` site and a row reds on an unlisted one. Say in the PR which, and why.
