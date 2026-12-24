---
id: no-row-holds-a-refused-arcs-seed-to-another-arcs-tube
kind: issue
title: No row pins that a seed on a refused arc is held by another arc's tube
status: open
opened: 2026-12-23
priority: P3
cost: E
---

Filed by the `sectarms/spline-node-at-rest-osculating` lane.

## What

`ssi::handle::Banked::closed_loops` asks an arc refused at its tube once.
Later seeds on its traced states wait for the end. There the first refusal
whose own seed no tube holds is raised; where a later branch's tube holds
every refused seed, each waiting seed no tube holds is traced itself.

No row reaches that last loop: it needs a seed whose arc is refused at
its tube while another certified branch's tube holds the seed.

Since PR 10021 (2026-12-23) no row is known to hold the rest of the memo
either. The pose that held it, a node a millimetre from its wall's side at
ε 1e-9, is now read, and the sizes at which that pose still refuses
(`node_rows::a_nearly_osculating_node_against_a_side_refuses_at_a_bounded_cost`)
ask one arc its certificate with the memo or without it. The rest of the
`spline_implicit` rows were not run to the end against that mutant.
`node_rows::a_loop_through_a_node_names_both_its_ends` reaches the memo at
ε 1e-11, for an arc refused over its samples. A pose that still straddles
at its node, at 84 s: the same wall with `x = −0.001 + 0.2·(0.3u + 0.7u²)`.

## Done when

A row reaches the waiting seeds' own trace, on a pose or on a constructed
bank, and is red with that loop taken out; and a row is red with the
refused arc not remembered (`at_the_tube` never true).
