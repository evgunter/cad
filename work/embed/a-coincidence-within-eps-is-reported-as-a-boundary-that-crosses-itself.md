---
id: a-coincidence-within-eps-is-reported-as-a-boundary-that-crosses-itself
kind: issue
title: A coincidence within ε is reported as a boundary that crosses itself, and the README describes only the change of side
status: open
opened: 2026-12-23
priority: P2
cost: E
---


## Finding

The embedding question answers `Crosses` on either of two witnesses (`crates/topo/src/clearance.rs`, `Crossing`):

- **a change of side**: a path of one face has a point clear of the other face on each side, so the two really cross;
- **a coincidence**: two points of pieces that share nothing, decided within ε of each other. That is a touch no record names. The faces may cross there or not, and the witness does not say.

Two texts say only the first.

- The at-rest finding `BoundaryMeetsItself` (`crates/topo/src/validate.rs:6239`, on `embedgate/gate`) ends "so the boundary crosses itself" for both. For a coincidence that is more than was shown.
- `crates/topo/README.md`, "The embedding question", describes "Shown to cross" as the change of side alone.

**Measured** on the gate (`300744510a`), found while answering a review of PR 10023: a part whose edge lies on the unit cube's face `z = 0`, along its rim `y = 0` and `d` inside it, tied to the face and not to the rim. From `d = 0` to `0.9ε` the cube's wall `y = 0` and the part's sloping face are reported as crossing, with two points 0.25ε to 0.9ε apart. They touch within ε along the rim and do not cross. Refusing the body is right: the touch is unrecorded.

## What it needs

The finding's sentence and its recourse chosen by the witness: a coincidence is a meeting the body does not record. The README's bullet to name both witnesses, which is design text and waits for Ev.
