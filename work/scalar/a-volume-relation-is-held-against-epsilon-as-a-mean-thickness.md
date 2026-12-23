---
id: a-volume-relation-is-held-against-epsilon-as-a-mean-thickness
kind: issue
title: A volume is held against its limit as a mean thickness against ε, and the claim cannot state a tolerance
status: open
opened: 2026-12-23
priority: P1
cost: M
---

`topo::props::settle::relation_step` decides `V ≤ b`, `V ≥ b`, and
through `contains_step` `lo ≤ V ≤ hi`, by holding `(b − V)/A` against the
band, `A` the measured surface's area. `contains_step` holds
`(hi − lo)/A` the same way. That quotient is how far the whole boundary
would have to move on average. It is not the distance of any point.

So a volume at its limit gets no answer, and neither does one that is
within ten times ε times the area of it.

**Settled by Ev on PR 10110 (2026-12-23)**: the claim states its own
volume tolerance (`docs/DESIGN.md` `[tolerance.measure]`), and nothing is
held against ε as a thickness.

## Done when

`docs/DESIGN.md` `[tolerance.measure]` is true of the volume door:

1. `Settle::AtMost` and `Settle::AtLeast` take a tolerance beside their
   bound, required, zero allowed and a negative one refused. `Contains`
   already states its room as its two ends. The Python door takes it too.
2. `settle::relation_step` and `contains_step` widen the enclosure by a
   bound on what a move of less than ε can change, and read the widened
   enclosure as a sign is read: with no band, no `Margin::over_lever` and
   no division by the area. What `ε·A` leaves out is bounded and not
   dropped: on a wire of radius 10ε it is 5% of `ε·A`, and on a ball of
   that radius 10%. The area's upper end is the one that is read.
3. An undecided claim says which it is: the model does not fix the volume
   finely enough, with the least tolerance that it would hold at (and the
   ε that would do instead), or the refinement stopped first, as today.
4. The empty body is answered (its area is zero, and today's quotient is
   poisoned), and a containment whose ends are reversed is refused by
   comparing the two numbers, with no area in it.
5. `volume_holds` and the other tests that widen a claim by `2·K·ε·A` by
   hand state the tolerance instead.

The document has no volume yet
(`a-mass-property-cannot-be-measured-in-a-document`, ATREST). When it has
one, its assertion carries the tolerance as a third variable
(`docs/ERROR-DESIGN.md` E10) and the GUI offers a default that its user
sets.

Found by the census on
`a-mean-width-or-thickness-is-not-a-distance-margin` (2026-12-23), which
leaves these two sites out.
