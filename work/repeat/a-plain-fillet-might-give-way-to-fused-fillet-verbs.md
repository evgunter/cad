---
id: a-plain-fillet-might-give-way-to-fused-fillet-verbs
kind: issue
title: A plain fillet might give way to fused X_fillet_Y verbs, as fillet_arc already is
status: open
opened: 2026-12-06
priority: P2
cost: M
design: true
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

## Weighed (2026-12-06)
Two Opus designers both recommend keeping `fillet` and giving a line fillet's open arrival its own lattice states. Full fusion (`fillet(r, side)`) is the named alternative. Put to Ev on the `[ev]` PR from branch `repeat/ev-an-open-corner-is-a-lattice-state`.
