---
id: one-end-rule-for-every-lane
kind: unit
title: One end rule for every lane: a root joined to a span end by a run everywhere decided on the other object is that end's meeting; a gap chord otherwise escalates
status: review
opened: 2026-11-30
priority: P0
cost: M
refs: [a-loop-seam-meeting-the-neck-cylinder-at-its-edge-reads-in-band]
branch: splice/one-end-rule
pr: 7920
---


Filed by the SPLICE orchestrator from the design fork "what a span end owns in the band's gap" (three designers, agreed; `[ev]` PR 7887, which states the rule in the geom-brep README's C5 curve × face clause). Parked on that PR's ruling.

## What

Today three readers state the end rule three ways:

- **`topo::boolean::reduce::wall_crossing`'s doc:** "a root the band cannot separate from an endpoint is that endpoint's own incidence".
- **`geom_brep::curve_face::cross::place`:** refuses a root whose end chord is in the gap (`PlaceWhy::End`).
- **`geom_brep::curve_pair::span`:** `Span::place_param`/`ends_place` refuses a gap chord, and `Span::held_end` holds an undecided order at the end.

## The rule (as PR 7887 words it)

A root joined to a span end by a run everywhere decided on the other object is that end's meeting, whatever its chord to the end. A root near an end with no such run, its chord to the end in the band's gap, escalates. All three readers read this one rule from one home.

## Rows owed (from the designers)

- An end 10.5ε off the object with a root 9.5ε along: refuses. A chord ball owned unconditionally would lose that root.
- An end decided on the object with a root joined to it by an in-band run: the end's.
- A root 3ε along, not joined to the end: refuses.

## Order

It lands before `a-stretch-near-a-faces-boundary-is-read-by-the-boundary-pass-and-the-door`, which calls it.
