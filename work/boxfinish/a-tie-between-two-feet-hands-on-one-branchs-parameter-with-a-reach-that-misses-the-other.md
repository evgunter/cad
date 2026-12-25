---
id: a-tie-between-two-feet-hands-on-one-branchs-parameter-with-a-reach-that-misses-the-other
kind: issue
title: A tie between two feet hands on one branch's parameter with a reach that misses the other, so a box is On at a place its members are not
status: closed
opened: 2026-12-24
closed: 2026-12-25
pr: 11169
branch: boxfinish/a-pick-off-the-record-holds-for-every-member
priority: P1
cost: M
---

## What

`Curve3::held` and `Foot::least` (`crates/geom/src/curves/on_carrier.rs`)
keep the nearer of two feet, a pick off the record (ledger row F32,
`smaller`). At a tie the one in hand is kept. The two can stand on two
branches of the carrier, and `OnCarrier::On { t, reach }` then hands on one
parameter with a reach that covers its own branch alone.

Measured at the default ε, on a cubic hairpin whose branches lie 4e-10
apart (inside the zero), the foot held to `(0.01, 0.92)` from the seed 0.08:

| the point's height between the branches | answer |
|---|---|
| box `[0, 4e-10]` | `On` at 0.08, reach 1.9e-15, nothing left open |
| members up to 1.9e-10 | `On` at 0.08 |
| members from 2.1e-10 | `On` at 0.92 |

So a box certifies a place that is not its members'. The ledger row accepts
this because the at-rest gate certifies that a carrier does not come so near
itself. The gate does not ask that yet
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`), so nothing
stands behind it.

No body that reaches it is known. The readers that hold a foot to an
interval are the tube pieces of a section's component
(`CarriedComponent::witness`, `pair_section.rs`) and `Curve3::foot_within`'s.

## What is owed

At a tie between feet farther apart along the carrier than their reaches,
the kept foot's reach grows to cover the other, so that what is decided
along it stays open. The seam of a closed carrier is no such tie: its two
ends are one point by construction, by the period where there is one, and by
its end points where a clamped spline closes.

What it costs is measured first: this is the one of the picks whose cure can
lose a certificate that is right.

## What was done

At a tie that a box leaves open, the kept foot's reach grows to hold the other
foot's place and reach too, by the way along the carrier (`Foot::covering`). The
box of the table is no longer on at 0.08: its reading stays open there. No
certificate was lost over the suites, since no tie of two places further apart
than the zero was read on. A tie at `f64` is decided, so no answer moves there.

**Two more ways to the same fault**, found by drawing 90,000 boxes against
their members, and cured with it. Where the search from the seed settles at a
member and not over the box, the box takes the other foot by a decided gap.
And where a box leaves open whether an end is near enough to be searched from,
some members never find what the box then takes. The first now bounds nothing,
and the second covers both.

A foot that is searched from one seed, on a carrier within the zero of itself,
ties with nothing. Its branch stays the at-rest gate's to tell
(`work/embedgate/the-at-rest-gate-certifies-embedding.md`).
