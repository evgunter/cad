---
id: a-zigzag-turned-about-a-line-a-hair-off-its-feet-walks-past-forty-minutes
kind: issue
title: A zigzag's quarter turn about a line 1e-13 off its feet walks past forty minutes at rest
status: open
opened: 2026-12-24
priority: P2
cost: M
---

## Finding

`a_profile_touching_its_axis_twice_revolves::a_line_refused_without_building_is_refused_by_the_build`
(`crates/sweep/tests/a_profile_touching_its_axis_twice_revolves.rs`, a slow
row that came from main) gives no answer in 40 minutes on the gate, at the
default ε.

**Main takes 0.75 s for the whole row** (its entry in `.config/nextest.toml`),
since main's finish does not ask the embedding question. What main's question
would say of this body, and in what time, was not measured, so this is the cost
of asking and not known to be a cost of the gate's own readings.

It revolves three profiles about lines on and beside their feet. One of the
builds is the whole cost: the zigzag, which touches its axis at two single
vertices, by a quarter turn about `x = -1e-13`, a line a hair to the outside
of the two. The same profile about `x = 0` and `x = 1e-13` finishes in under a
second, and so do all the U's builds before it. The builds after it were not
reached.

A debugger puts the time in the at-rest embedding question's walk, in
`separated_by_support` (`crates/topo/src/clearance.rs`): cell pairs that the
walk goes on cutting and that it tells apart by their supports or not at all.
Which pair of faces it is was not found.

## What is owed

Which pair spends the walk, and an answer: a refusal that names the reading it
lacks, or the pair read. No budget stops it in a usable time: the decision
bound is 2²⁶.
