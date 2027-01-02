---
id: two-pieces-of-one-spheroid-are-not-told-apart
kind: issue
title: A body in several pieces of one spheroid takes no further Boolean, where a sphere's does
status: open
opened: 2026-12-27
priority: P2
cost: M
parent: an-ovoid-cannot-be-authored
---


A solid spheroid less a cube of half-side three quarters of each radius is
six caps of one wall. A second cut of that body, whose plane meets the
caps, is refused with

`SolidsOverlap { operand: A, unread: FallbackExtentUnsupported { "a curved
face's box overlaps a face of the other solid, no crossing …" } }`

(`crates/topo/src/boolean/section_cert.rs:748`), where the ball less the
same cube takes the cut. Measured at `f64` and the default tolerance, at the
radii (1, 1.5), (1.5, 1) and (1, 100).

The operand's own solids are read against each other first
(`boolean::solid_pairs`), and two caps are two faces on one spheroid, a pair
that no section reads (`geom_brep::intersect::route`'s spheroid row). Not
traced past the refusal. What it needs is the answer that a sphere's pair
has for two faces on one carrier: the two meet only where their trims do.
That is less than a section of two spheroids, which stays refused
(`a-spheroid-face-has-no-offset-blend-or-section-with-a-curved-face`).
