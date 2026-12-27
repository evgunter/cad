---
id: main-red-no-body-refuses-across-the-planes-edge-at-interval-now
kind: issue
title: Main red: no body refuses across the plane's edge at Interval any more, where a row owes two
status: open
opened: 2026-12-27
priority: P2
cost: E
---

`sweep::all self_intersection_proves_injectivity::a_node_of_one_shared_arc_is_parted_by_its_pencil`
(`crates/sweep/tests/self_intersection_proves_injectivity.rs:6183`, slow set, ε 1e-9) is red. It lists the bodies that refuse
across the plane's edge at `Interval`, two of them ("at a right angle, the rod less the foot", as built and turned about a
generic axis), and none refuses now.

Those two are the refusal that `embedcorner/a-plane-and-its-own-wall-refuse-across-their-edge-at-a-node-at-interval` is about,
so main may have cured it. If the answer at `Interval` is right there, the list is emptied and that row closed.

Seen in the hosted slow run 52057853602 on PR 11768's head, and the same on that head with the PR's change switched off, both
on main of 2026-12-27, about 03:00Z. Which merge moved it is not traced.
