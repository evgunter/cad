---
id: one-end-rule-for-every-lane
kind: unit
title: One end rule for every lane: a root joined to a span end by a run everywhere decided on the other object is that end's meeting; a gap chord otherwise escalates
status: closed
opened: 2026-11-30
priority: P0
cost: M
refs: [a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band]
branch: splice/one-end-rule
closed: 2026-12-02
pr: 7920
---


Filed by the SPLICE orchestrator from the design fork "what a span end owns in the band's gap" (three designers, agreed; `[ev]` PR 7887, which states the rule in the geom-brep README's C5 curve × face clause). Parked on that PR's ruling.

## What

Today three readers state the end rule three ways:

- **`topo::boolean::reduce::wall_crossing`'s doc:** "a root the band cannot separate from an endpoint is that endpoint's own incidence".
- **`geom_brep::curve_face::cross::place`:** refuses a root whose end chord is in the gap (`PlaceWhy::End`), and a searched root whose reach along the carrier holds the end with no run joining its candidates to it (`PlaceWhy::Reach`, PR 7746). The ring composite's walk answers before it for a crossing bracketed within the band's zero of an end that itself reads ON: the end's meeting, at the end's own parameter (`composite::walk::near_end`).
- **`geom_brep::curve_pair::span`:** `Span::place_param`/`ends_place` refuses a gap chord, and `Span::held_end` holds an undecided order at the end.

## The rule (as PR 7887 words it)

A root joined to a span end by a run everywhere decided on the other object is that end's meeting, whatever its chord to the end. A root near an end with no such run, its chord to the end in the band's gap, escalates. All three readers read this one rule from one home.

## Rows owed (from the designers)

- An end 10.5ε off the object with a root 9.5ε along: refuses. A chord ball owned unconditionally would lose that root.
- An end decided on the object with a root joined to it by an in-band run: the end's.
- A root 3ε along, not joined to the end: refuses.

## Order

It lands before `a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door`, which calls it.

## Closed (2026-12-02, PR 7920)

**The rule's one home.** `geom_brep::curve_pair::Span::place_root` (with `end_rule`) now holds the rule PR 7887 ruled: a root whose chord to the end decides Zero is the end's; a root joined to an end by a run certified within the band of the object is the end's, whatever its chord; otherwise a gap chord escalates. `place_param`, `held_end`, `curve_face::cross::place`, `pose::reaches`, `face_crossings` and `wall_crossing` read it.

**The run.** It is certified by `curve_face::carrier_distance::run_on`, an upper bound on the surface's distance. `piece_range`/`piece_curl` are the one home of that bound, read from below by `localize`.

**The type.** A run-joined root is `OnSpan::Joined { end, run, root }`, so the compiler makes every reader handle it. A trimmed-face reader applies the guard (`face_reading::joined_on_face`). Where the guard does not clear, it reads the root at its own place (`curve_face::own_place`), which is main's reading.

**The touch reading** (the orchestrator's ruling): a touch whose in-band arc reaches the end is the end's.

**What remains.**
- The stretch reading that retires the own-place fallback is `a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door`.
- The curve-pair reader past the escalation is `a-root-joined-to-an-end-past-the-escalation-refuses-in-the-curve-pair-reader`.
- The split plane's window is `the-split-planes-window-at-a-recorded-end-is-a-second-statement-of-the-end-rule`.
- The bisector and planar tangency windows are `the-bisector-line-arm-and-the-planar-tangency-window-read-an-end-by-their-own-instruments`.
- `own_place`'s panic is `own-place-panics-on-a-root-its-chord-puts-at-an-end`.
