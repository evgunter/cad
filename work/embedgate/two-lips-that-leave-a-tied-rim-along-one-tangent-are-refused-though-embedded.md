---
id: two-lips-that-leave-a-tied-rim-along-one-tangent-are-refused-though-embedded
kind: issue
title: Two faces that leave a tied rim along one tangent and curve apart are refused by the link at the rim's vertex and by the question, though the body is embedded
status: open
opened: 2026-12-24
priority: P2
---

## Finding

Two rings of one solid on one rim, tied by its record. The lower ring's top is flat, and the upper ring's underside leaves the rim along it and curves up off it. The solid is embedded. The gate refuses it twice:
- **tier 3′**, at the rim's vertex: `BoundaryCrossesItselfUndecided { why: Curved(Unreadable) }`. The link orders the sheets by their directions, and the two lips have one direction there.
- **the question**, asked anyway, runs to its budget: no reading parts two faces that share an edge and a tangent plane along it.

Pinned refused by `sweep` `two_rings_on_one_rim::two_lips_tangent_along_the_rim_are_refused_by_the_sides_and_the_question`. It fails closed. The same two lips 100 ε below the tangent are a crossing to the sides, and with a gap between them they are embedded (the rows beside it).

## What is missing

The order of two sheets round an edge at second order, in both readers. Inside one solid's own shell the question has one across an edge tier 3 reads tangent (`EdgeClass::End`); a tie brings no such class.
