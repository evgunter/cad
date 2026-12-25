---
id: a-right-restart-is-refused-beside-a-knot-the-carrier-may-crease-at
kind: issue
title: A right restart is refused within a few zeros of a double knot, a corner or a loop's seam
status: open
opened: 2026-12-23
priority: P2
cost: M
refs: [a-one-sided-test-inside-a-search-logs-an-escalation-the-search-answers-past]
---


## The finding

`geom`'s `Curve3::restart` (`crates/geom/src/curves/on_carrier.rs`)
settles a spline's foot again from the piece the Off's walk kept, and
takes it only where the carrier runs one way over the stretch from that
piece's start (`Curve3::one_way`). A stretch that may hold a crease is
not one way, and the bound it reads
(`NurbsCurve3::accel_upper_bound_over`) is infinite over a knot whose
multiplicity allows one. So a restart that is right is refused close by.
Measured by PR 9931's first review:

| Beside | Refused where the point's foot stands |
|---|---|
| a double knot, the curve smooth across it or not | 0.5 to 9 zeros past it |
| a corner | 2 to 9 zeros past it |
| a loop's seam | 2 to 9 zeros before it |

**A double knot the curve is smooth across counts as a crease**: the
bound reads the knot vector and not the control points.

## What it costs

An escalation, and only where the point's first foot has failed as well.
None of the review's 24,310 points at `f64` landed there.

## What a unit owes

A one-way reading that crosses such a knot: the tangent's jump read at
it, zero where the curve is smooth, beside the change over each side. The
argument on `Curve3::restart` needs only that the tangent stays within an
angle over the stretch, so a small jump is allowed too.
