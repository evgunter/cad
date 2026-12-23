---
id: a-plain-fillet-might-give-way-to-fused-fillet-verbs
kind: issue
title: A plain fillet might give way to fused X_fillet_Y verbs, as fillet_arc already is
status: closed
opened: 2026-12-06
priority: P2
cost: M
design: true
pr: 8631
closed: 2026-12-09
---


Ev on `[ev]` PR 8600 (2026-12-06): "if `fillet` is causing so many problems we could consider getting rid of it and having only `X_fillet_Y`-style things, like we already have for `fillet_arc` etc".

The question: whether a plain `fillet(r)` between two binder-bound sides should be replaced by fused verbs that name both sides at once. Every recurrence of the naming flow PR 8600 removes came from the plain fillet's deferred arrival:
- the arc credited to the resolving step;
- the run-out takeover;
- the refusal charged to the resolving step;
- the emission-timed spans.

After the one-namer build those are handled by construction, so the question is whether the vocabulary is still worth simplifying. Things to weigh:
- the PATHS §2 entry rule ("a fully-filleted loop is a cyclic sequence of [corner, side-bindings] units") and the rounded ring `[ev]` PR 8561 rules;
- what a fused form would need to bind both sides;
- `arc_onto`, which is deferred the same way;
- authoring ergonomics in Python and the GUI.

A `design` question: weigh with two designers before it goes to Ev. Not blocking: the one-namer build stands either way.

**An interim refusal waits on this ruling.** PR 8642 refuses an arc leg from a point that a binder pair put on a plain fillet's straight arrival (`fillet, at(p).angle(θ), arc_to(…)`, and likewise `tangent_arc_to`, `arc_fillet` and `arc_fillet_arc`). The refusal is `PathError::ArcLegOnBoundArrival` and the predicate is `order::arc_leg_leaves_no_bound_arrival`. Without a run-out takeover, no step draws the straight from the fillet's tangent point to `p`. The predicate retires when Ev rules on `[ev]` PR 8631. If the open corner becomes a lattice state, the order becomes an absent table row, and the predicate and its `PathError` kind go with it. Until then the far-end anchor `.angle(θ).to(p).tangent()`, followed by the arc, builds the same chain.

## Weighed (2026-12-06)
Two Opus designers both recommend keeping `fillet` and giving a line fillet's open arrival its own lattice states. Full fusion (`fillet(r, side)`) is the named alternative. Put to Ev on the `[ev]` PR from branch `repeat/ev-an-open-corner-is-a-lattice-state`.

## Ruled (2026-12-08)
Ev, in chat: the walk carries the tip's lattice state and nothing else, so no state records a piece owed to a later step. One verb, `fillet(from, r, to)`, replaces `fillet`, `fillet_arc`, `arc_fillet`, `arc_fillet_arc`, the arrival binders, the far-end `.to(p)` and the seam `.to(Start)`. `from` is `Ahead` or an incoming arc spec. `to` is the arrival in full: `Line::along(dp)`, `Line::ends_at(p, dir)`, `Arc::Center`, `Arc::Radius`, `Arc::Via`. `arc_onto` carries its direction in its target.

This retires the arrival states, the `ArcOnto*` states, `ArcLegOnOpenFillet`, `ArcLegOnBoundArrival` and `FarEndAnchorWithoutFillet`. The seam fillet no longer retrims the first piece: it draws its own straight to the entry point, so `SeamRetrimsArcFirstSide` retires too. Written into `docs/PATHS-DESIGN.md` (§2, §2a items 4 and 6, §2c amendment, §3) on `[ev]` PR 8631.

The same day, on an audit of what else a step reads, Ev ruled four more points. The state is what is known about position, the incoming bearing and the outgoing bearing, and the joint kind is the outgoing bearing's mode. Junction and seam levers use the current step's own leg only. The run line is a representation of the direction value. `line_to` is checked from any tip whose bearing is known.

## Closed
2026-12-09, `[ev]` PR 8631 merged (Ev). The fillet family became one `fillet(from, r, to)`, and the walk carries only what is known. The build is `the-walk-carries-only-what-is-known-and-fillet-takes-from-and-to`.
