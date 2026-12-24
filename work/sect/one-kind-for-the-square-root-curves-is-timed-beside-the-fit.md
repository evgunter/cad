---
id: one-kind-for-the-square-root-curves-is-timed-beside-the-fit
kind: issue
title: One kind for every section that is one square root over an angle is built as a probe and timed beside the compact fit
status: parked
opened: 2026-12-24
priority: P1
cost: H
blocked_on: [a-fitted-section-holds-a-span-for-every-step-of-its-march, each-hole-of-a-curved-wall-is-placed-by-crossing-every-other-hole, a-loops-turn-is-read-off-an-area-taken-twice-at-sixteen-pieces-a-span]
---


C1 (`crates/geom-brep/README.md`) lets speed earn a curve a kind of its own
only by measurement: on an ordinary part, with the defects found in its
readers repaired, the fitted route misses the mark and the kind, built, meets
it. This row takes that measurement for the one class in question.

**The class.** On a cylinder or a cone, each ruling meets a sphere, a
cylinder, a cone or a plane where a quadratic says. So the section is
`A(θ) ± √D(θ)·B(θ)`, with `θ` the ruling's angle: a rod through a ball off its
axis, a pipe joint. A torus cut by a plane parallel to its axis is such a
curve in the tube's angle, and is the one member that has a kind today
(`Spiric`).

**The part.** Ten pins of radius 0.2 through a cylinder of radius 0.5, united
in one operation, which cuts twenty loops. On `sect/fitted-spans` at
`a3562ee921e` it takes 8.5 s and 100.7 × 10⁹ instructions. 33.4 of these are
tier 3's placing of each hole against every other, and 3.8 the join's reading
of a loop's turn. Each has a row, and this one waits for both, and for the
fit. The rest is near 63: march and proofs 23.6, volumes 11.3, contacts 8.6,
images and the join about 20.

**What is not known.** A `Spiric` oval costs 0.19 for the whole operation, but
one of its two faces is flat. Nobody has a figure for a formula between two
curved walls, whose volumes and images may cost as much either way.

## Done when

1. Ten pins, and one rod through a ball, are timed on the compact fit with the
   three rows above landed.
2. If ten pins still miss the mark (about half a second is today's; a second
   is a clear miss), a throwaway kind for a cylinder's rulings against a
   cylinder and a sphere is carried end to end, its edges as operands
   included, and timed on the same two parts.
3. The answer is written beside C1. Either the class gets one kind, which
   replaces `Spiric`, with the part and both figures; or it does not, and what
   becomes of `Spiric` is settled by the same rule.
4. Stop and keep the fit if a reader of the kind has to ask which pair of
   surfaces a curve came from.
