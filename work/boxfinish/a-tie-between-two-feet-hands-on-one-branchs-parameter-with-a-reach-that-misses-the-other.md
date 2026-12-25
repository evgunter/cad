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

A foot carries what it says of every member of the box (`Own`,
`crates/geom/src/curves/on_carrier.rs`): bounds on the gap of the foot that a
member keeps, and a reach along the carrier that holds that foot's place. A foot
is dropped from a pick only where every member keeps the other. Else the kept
one's reach grows to hold it (`Foot::reach_over`), by the shorter way where the
carrier closes. Whether a clamped spline closes is a proof on its two ends
(`Curve3::closes_after`), so a zero that holds in the expressions is heard. The
box of the table is no longer on at 0.08. At a scalar that is a point there is
one member, and no answer moves.

**More ways to the same fault**, found by drawing boxes against their members
and by two reviews, and cured with it:
- a search from the seed that settles at a member and not over the box. Nothing
  is then said of a member's foot, and the box is on nowhere by its gap;
- an end that some members alone search from;
- a third foot, decided nearer than the kept one of a tie and not than the other.

**What it costs**: a tie of two places further apart than the zero is no longer
on, and neither is a foot beside a search left open, though every member has it
(`a-search-left-open-over-a-box-costs-a-foot-that-every-member-has`).

**What it does not reach**: a member's own search can start elsewhere than the
box's, and lead to another branch
(`a-search-over-a-box-starts-at-one-place-and-a-members-can-lead-to-another-branch`).
