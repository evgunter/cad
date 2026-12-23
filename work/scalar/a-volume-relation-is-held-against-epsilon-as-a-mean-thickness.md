---
id: a-volume-relation-is-held-against-epsilon-as-a-mean-thickness
kind: issue
title: A volume against a user's bound is held against ε as a mean thickness, and two ratified clauses disagree on whether it may be
status: open
opened: 2026-12-23
priority: P1
cost: M
design: true
---

`topo::props::settle::relation_step` decides `V ≤ b`, `V ≥ b`, and
through `contains_step` `lo ≤ V ≤ hi`, by holding `(b − V)/A` against the
band, `A` the measured surface's area. `contains_step` holds
`(hi − lo)/A` the same way. That quotient is how far the whole boundary
would have to move on average. It is not the distance of any point.

Two ratified clauses of `docs/DESIGN.md` disagree on whether it may be
held against ε:

- `[intrinsic.epsilon]`: "A quantity that is not such a distance (a mean
  width 2A/P, a mean thickness V/A) decides nothing against ε."
- `[tolerance.measure]`: "The door refines where the enclosure is widest
  until the predicate is definite, the enclosure lies wholly in the band,
  refinement stops paying, or the budget is spent". A volume enclosure can
  lie in the band only if some length stands for a volume. The same
  clause says that "the model defines its measures only to ε of boundary
  displacement".

**The question**: what does a volume within ε of boundary displacement
of the user's bound answer? The candidates seen so far:

- Keep the length for a relation against a bound, and say in
  `[intrinsic.epsilon]` why this one is allowed.
- Decide on the enclosure alone: definite once it excludes the bound,
  and otherwise refused as a quadrature limit. A volume that equals the
  bound exactly is then never decided at `Interval`, and at `f64` it is
  decided by its last bits.

Until it is answered, both sites and both clauses stay as they are.

Found by the census on
`a-mean-width-or-thickness-is-not-a-distance-margin` (2026-12-23), which
leaves these two sites out.
