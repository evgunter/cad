---
id: the-pinned-joints-two-face-pair-at-its-moving-slab-spends-the-pair-budget
kind: issue
title: The pinned joint at v-degree 1, its self pairs certified at order two, spends the pair budget on two-face pairs at the pinned apex, beside the pinned slab's collapsed sides
status: dispatched
opened: 2026-12-21
priority: P1
refs: [a-collapsed-side-whose-rulings-part-at-second-order-has-no-certificate, a-pinned-sub-arc-joint-loft-is-refused-at-rest-on-the-gate, a-pair-sharing-a-vertex-alone-routed-to-the-certificate-cannot-be-told-a-touch-away-from-it]
---

**It blocks EMBEDGATE's landing on main.** Main builds this pin; the gate refuses it.

## Finding

`sweep::all pinned_corners_at_the_loft_door::a_joint_pinned_in_one_slab_only_refuses_at_degree_two_and_builds_at_one` (`crates/sweep/tests/pinned_corners_at_the_loft_door.rs:188`) lofts a half disc at v-degree 1. Its section 1 is section 0 turned about the apex tangent (`:197`). Main builds it, asking no at-rest question.

On `embedgate/second-order-collapse` (PR 9743), the order-two readings at a collapsed side certify the self pairs of both collapsed faces at depth 0 to 2: `4v1` (high side `u = 1`) and `5v1` (low side `u = 0`), the two quarter walls of the pinned slab. The loft then refuses `EmbeddingUncertified { Budget { Pairs { max_cell_pairs: 65536 } }, a: 5v1, b: 8v1 }` after 248.1 s (local, gate env, opt 1, `--profile ci`, at that branch's head). That is a two-face pair, which spends the whole cell-pair budget.

## Diagnosis (instrumented and prototype runs, local, opt 1; no code kept)

**Four pairs spend the budget, not one.** The query's pair budget is shared, and `5v1 × 8v1` is only the pair it stopped on. The splits last logged for each pair, all still growing at depth 41 to 44:

| Pair | Shares | Splits logged |
|---|---|---|
| `2v1 × 5v1` (bottom cap, first slab's quarter wall) | edge `3v1` | 20,480 |
| `2v1 × 4v1` (bottom cap, first slab's other quarter wall) | edge `2v1` | 20,480 |
| `5v1 × 8v1` (first slab's quarter wall, the second slab's above it) | edge `8v1`, the middle section's quarter arc | 12,288 |
| `4v1 × 7v1` (the mirror of `5v1 × 8v1`) | edge `7v1` | 8,192 |

In each, one face is a wall of the pinned slab (`4v1`, `5v1`) with its collapsed side at the apex, vertex `3v1`, and the shared edge is an arc ending there. The splits are all beside the apex, along the whole collapsed side, and their number doubles about every four levels.

**A reading is missing; no enclosure is too wide.** The plane of the shared arc parts the two faces exactly. Along the wall, with `t` from the apex and `b` the chart distance from the shared edge, its height off that plane is `c·t²·b`, `c` of one sign. `sign_on` reads a wall at its collapsed side to first order in `t` only:
- on a cell at the collapsed side and off the shared edge, `n·S_t`, which is zero there;
- on a cell at the corner of the two, `n·S_tr`, which is zero there too.

Every ruling leaves the apex along the shared arc's own tangent, so any separator holding the arc has both at zero. No smaller cell at the apex changes that. PR 9743 reads the next order for a wall against itself only.

**The next order signs them.** A prototype read `n·S_tt` on the first kind of cell and `n·S_ttr` on the second, through the doors PR 9743 added:
- on the half cells, `n·S_ttr` is in `±[0.756, 1.011]`, and the depth the zero first order concedes is about 1e-30 m;
- `5v1 × 8v1` and `4v1 × 7v1` certify within 5 splits, and `2v1 × 4v1` and `2v1 × 5v1` within 11, at depth 5 or less.

**The pin still does not build then.** It refuses in 12.6 s, where it spent about 250 s, at `Uncertified { 2v1 × 7v1, shared: Vertex 3v1, arm: Departure }`: the bottom cap and a wall of the second slab, which share the apex alone. An edge of each leaves the apex along one ray. The full turn and the sub-arc joint refuse in the same arm at their pinned vertex, on two plane caps `1v1 × 2v1`, with or without the prototype. `tied_apart` is the arm written for a pair that shares a vertex alone and leaves it along one ray. Why it does not part these pairs is not traced.

## What would settle it

1. The order-two reading of a collapsed side in the two-face separators (`sign_on`, and the carrier arm for a cap). It is a new reading, so it is weighed before it is built.
2. Then `2v1 × 7v1`, as its own finding: trace why the arm at a tied vertex does not part it.

The pin stays red on this row, in the slow set (`.config/nextest.toml`), asserting the build main makes.
