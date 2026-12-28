---
id: an-arcs-end-on-a-walls-side-may-ask-for-less-than-its-place
kind: issue
title: The one-arc proof places an arc's end along the wall's side to within ε, which a shallow crossing makes ill-conditioned, where an end near the side and both surfaces may do
status: open
opened: 2026-12-23
priority: P3
cost: H
design: true
---


Raised in the review of PR 10186 (2026-12-23). Nothing here is wrong today.

## The question

`near_end` (`crates/geom-brep/src/ssi/one_arc.rs`) asks whether the true
crossing of the partner with the wall's side stands within ε of the
arc's end. At a crossing of sine s the reading has to resolve the
partner's form to ε·s, which at ε 1e-12 and s = 2.4e-3 is about eleven
ulps of its terms, so PR 10186 reads it in double-double
(`ImplicitForm::value_at`) and moves the crossing to its root.

A weaker question is well-conditioned: does the end lie within ε of the
side, of the wall and of the partner, where the window's corners already
show that one arc reaches the side? PR 9975 asks no more of an edge along
its length.

## What it gives up (by reading, not built)

The end is then within ε/s of the true crossing along the side, and not
within ε: about 400 ε at that sine. The stretch between the two is
within ε of the side and of both surfaces.

## What decides it

Whether anything reads that end as a place. A second reader that finds
the same corner by itself (the neighbouring face's trace, a boolean's
edge against the partner, a vertex merged by distance) lands on the true
crossing and would not match within ε. If ends are matched by position
anywhere, the sharp reading stays. If they are matched by what they lie
on, the weaker question is enough.

It changes what the one-arc proof claims in ratified text, so it is a
design fork for Ev, and not a refactor.
