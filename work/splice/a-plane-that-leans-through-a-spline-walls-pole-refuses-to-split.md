---
id: a-plane-that-leans-through-a-spline-walls-pole-refuses-to-split
kind: issue
title: A plane that leans through a spline wall's pole, off its axis, refuses to split
status: open
opened: 2026-12-29
priority: P2
cost: H
---

A plane that goes through an egg's pole and does not hold its axis cuts the
wall in a curve that starts at the pole and is no line of the chart. The
section refuses it: `Unaccounted`, "collapses to a point on the plane, and the
plane does not cut the wall along whole lines of its chart from there"
(`pair_section/spline_implicit/pole_lines.rs`). It refused before as "a point
not decided clear of the plane".

Along the collapsed side the height `φ` is zero, so the march and the
regularity sweep, which read `φ` and its gradient, tell nothing from it there.
Off the side `φ = v·ψ`, and `ψ` at the side is linear in the net's second row,
so the section's end on the side is a simple zero of a spline of one variable.
That is the reading to build: `ψ` in place of `φ` in the cells on the side.

**Rows:** the egg cut by a plane through its north pole at 30°, 45° and 60° to
the axis, each half against a volume that no kernel code computes; a plane
tangent at the pole still refuses.
