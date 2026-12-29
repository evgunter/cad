---
id: main-red-a-crossings-lobes-end-off-their-tubes-ray-at-the-least-epsilon
kind: issue
title: main red (slow set, least ε): a crossing's lobes refuse, an arc's end naming another ray than its tube
status: closed
opened: 2026-12-27
priority: P1
cost: M
closed: 2026-12-28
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

## Closed (2026-12-28, GREEN lane A): all three held on ONEROUND's rows for PR 11605

All three turned red at ONEROUND's PR 11605 (`33a3f5633c1`, "A settle's target is
its place as well as its residual"): each passes at the merge before it,
`4aa4b173b6d`, and fails at it, at ε 1.37e-12, checked locally. That fits the
row's finding that PR 11815 changes nothing here. On main `7b1271a29d6` each still
fails in the row's words and passes at the default ε.

- `a_crossings_lobes_are_carried_to_it` was pinned in round 13 (PR 11953) on
  `work/oneround/a-crossings-lobes-desync-at-the-least-eps-after-a-settle-reads-its-place.md`.
- `a_cone_pairs_crossing_is_carried_to_it` and
  `a_turned_graze_carries_or_refuses_its_seed_in_a_node` are pinned at the least ε
  on `work/oneround/a-settles-new-target-moves-seven-geom-brep-slow-rows-since-pr-11605.md`,
  whose five cone rows give the same desync there.

Whether `work/sectcone/a-crossing-tangent-within-the-band-names-no-ray-of-its-node.md`
shares the cause is left to ONEROUND with those rows.
