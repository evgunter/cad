---
id: the-tours-stackup-cost-at-the-switch-is-not-measured
kind: issue
title: The cost of a dual build on the tour (its three stack-up calls) is not measured at the switch
status: closed
opened: 2026-12-20
closed: 2026-12-24
priority: P3
cost: E
---


## The finding

The switch (PR 9610) undertook to measure a dual build's cost on the
corpus and the tour. It measured the corpus only: 1.18 plain builds at
one slot (the dev profile, one rayon thread;
`editor-core` `a_dual_builds_gate_refuses_where_its_record_does::the_cost_of_a_dual_build_at_one_slot`,
whose doc gives the command), 0.93 to 1.45 per document. The corpus
holds the tour's composed die (`die_composed_tour`, 1.05), but not the
tour itself: `demos/tour` is a cargo root of its own, and its three
`stackup()` calls run the record, an unseeded dual and one seeded dual
per parameter, which the corpus probe does not.

## Asks

Time the tour's three stack-up calls before and after the switch (or at
the request unit, which changes them again), and report the figure
against the undertaking (a request within 1.1 to 1.5 plain builds).

## Closed (2026-12-24, tracker clean-up): merged into `a-sensitivity-request-is-one-gated-build-and-the-record-goes`

The survivor already owes the same figure (a request's cost on the corpus and the tour, against 1.1 to 1.5 plain builds), and it changes the three calls that this row would time.
