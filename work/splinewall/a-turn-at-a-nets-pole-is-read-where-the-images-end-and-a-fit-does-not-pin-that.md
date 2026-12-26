---
id: a-turn-at-a-nets-pole-is-read-where-the-images-end-and-a-fit-does-not-pin-that
kind: issue
title: The turn at a spline net's pole is read from where the two images end, which a fitted image does not pin
status: open
opened: 2026-12-26
priority: P3
cost: M
refs: [a-closed-collapsed-side-has-no-turn-or-side-reading]
---

By reading; no body shows it.

At a spline net's collapsed side along a channel that the net closes, a joint's
element is the turn from the one image's end to the other's
(`singular_turn`, `TurnsAt::Side`, in `crates/topo/src/pcurves/decision.rs`).
Every point of that side is the one pole, so a fitted image that is close to
its edge in space may end anywhere along it. An iso image, a meridian's, ends
where it says.

Two edges that leave the pole close together, one of them on a fit, could so
read as one past the other. The element is then a period out, and the face is
the rest of the wall. The sector has to be narrower than the fit's error in the
closed channel at its end.

No kernel door makes such an edge today: a plane through a pole refuses
(`a-plane-through-a-spline-walls-pole-refuses-to-split`). An imported face
could have one.

## Fix

Read a fit's end from the edge's own tangent at the pole, as the analytic
charts do, or hold the fit's reach along the side as the mark's error.
