---
id: main-red-a-crossings-lobes-end-off-their-tubes-ray-at-the-least-epsilon
kind: issue
title: main red (slow set, least ε): a crossing's lobes refuse, an arc's end naming another ray than its tube
status: open
opened: 2026-12-27
priority: P1
cost: M
---

`geom-brep::all` `cone_pair_section::a_crossings_lobes_are_carried_to_it`
(`crates/geom-brep/tests/cone_pair_section.rs`) fails at ε 1.37e-12 and passes at
1e-9 and 1e-6:

> the lobes: the carry refused: Desync("a marched arc's end names another ray than
> its tube's last box's sector")

It fails in the same words on main `c1b0de8e9ad` with the march's settle as it was
before PR 11815 and with that PR's. `a_cone_pairs_crossing_is_carried_to_it` (its
narrow cone) and `a_turned_graze_carries_or_refuses_its_seed_in_a_node` (its graze
under motion 0) fail at that ε in the same words, on both sides too.

`work/sectcone/a-crossing-tangent-within-the-band-names-no-ray-of-its-node.md` has
the same refusal on a pair tangent within the band. Whether this is its cause was
not looked for, nor which merge turned the row.
