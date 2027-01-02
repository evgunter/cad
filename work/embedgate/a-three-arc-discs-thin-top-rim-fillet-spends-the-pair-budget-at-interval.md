---
id: a-three-arc-discs-thin-top-rim-fillet-spends-the-pair-budget-at-interval
kind: issue
title: At Interval a three-arc disc of radius 0.5 with a 1 mm fillet round its top rim, turned, is refused on the pair budget
status: open
priority: P2
opened: 2026-12-28
---


A valid body refused, by the embedding question at `Interval`. Found by PR
12037's review, at `774b8432a3`, by its scratch tests; not re-run since.

**The body.** `prism_at` of `arc_polygon(3, 0.5, origin)`, height 1, the edges
of its top circle filleted at `r = 1e-3`, turned 0.83 about `(2, 3, 6)/7`.

| scalar | with the wall's rate divided by its speed | as it is read since PR 12037 |
|---|---|---|
| `f64` | `Embedded`, 38,346 splits | `Embedded`, 38,303 |
| `Interval` | `Budget(Pairs)` | `Budget(Pairs)`, 65,517 splits both ways |

The pair refused is the cylinder `5v1` against the torus band `9v1`. At `f64` it
is most of the way through the budget too (65,536 pairs), so the walk is
expensive at both scalars and `Interval` only spends more. The cause is not
traced: which separator is tried on that pair, and why the two are not signed
under it. It is not
`a-quarter-turn-wall-is-not-signed-at-interval-so-a-thin-fillets-pairs-spend-the-budget`,
whose fix leaves the count unmoved.

**A place that can lose a sign as that wall's did.** `tied_read`
(`crates/topo/src/injective.rs`) takes a tied side's sign from the rate over
`|∇ψ|·|f|`, `|f|` off a box, which may hold zero where no member is zero. It
needs the sine's size as well, but the side could come from the rate alone, as
`leaves_by` reads it. No body is known that loses a sign there, and it is not
known whether this disc's pair reaches it.
