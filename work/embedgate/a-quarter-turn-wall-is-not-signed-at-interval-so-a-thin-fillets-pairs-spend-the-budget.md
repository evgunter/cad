---
id: a-quarter-turn-wall-is-not-signed-at-interval-so-a-thin-fillets-pairs-spend-the-budget
kind: issue
title: At Interval a quarter turn of a wall gets no sign beside a plane, so a cube with 1 mm fillets spends the pair budget
status: closed
opened: 2026-12-28
priority: P2
closed: 2026-12-28
---


A valid body refused, by the embedding question at `Interval`. Measured
2026-12-28 on main `405b44efc9d` and on the embedding gate `b9e4e59b09c`, which
read alike. Main's tests pass over it because main does not ask the question
when a body is finished. The landing census met it on the gate: the corpus
document `die_fillet` with its `Radius` set to 0.001
(`viewer`'s `the_corpus_answers_as_a_run_from_nothing`, seed
`0xdab0bb674ae56a5d`).

**The body.** The cube of side 1 with all twelve edges filleted at `r`. Its
volume at `f64` is the closed form's to 15 digits.

| `r` | `f64` | `Interval` |
|---|---|---|
| 0.125 | `Embedded`, 724 splits | `Embedded`, 1,311 |
| 1e-2 | `Embedded`, 1,196 | `Embedded`, 16,524 |
| 1e-3 | `Embedded`, 1,524 | `Budget(Pairs)`, plane `1v1` against wall `19v1` |
| 5e-4 | `Embedded`, 1,652 | `Budget(Pairs)` |

Each of the 24 pairs of a plane and the wall tangent to it costs about 5,200
splits at `1e-3`, growing as `1/r`; the budget is 65,536 for the body.

**The cause.** The separator tried is right, the plane through the shared edge
between the two faces, and the plane face is signed under it. The wall is not.
`leaves_by` (`crates/topo/src/injective.rs`) read the sign of `ψ`'s rate over
`|∇ψ|·|Φ_u|`, with `|Φ_u|` the norm of a box, and over a quarter turn that box
is `[0, 1.4·r]`. At `f64` its lower end is a rounding, about `1e-17`, and the
sign is read by luck. Halving the wall's cell does not help: while its other
edge is in reach its rectangle is grown back to the whole quarter turn
(`present_chart`), and that ends only where the cell is about `2r` long.

## Closed (2026-12-28): fixed

The rate is read for its sign alone and divided by nothing: a product of two
lengths is never negative, so the division could only lose the sign. At
`Interval` the cube then takes 1,336 splits at `1e-2` and 1,712 at `1e-3`
(PR 12037 at `26d5376bcc`), and in a trial of the fix on main `405b44efc9d`, 795
at 0.125 and 1,913 at `5e-4`. Pinned by `sweep`'s
`a_cube_with_millimetre_fillets_is_embedded_cheaply_at_both_scalars` and, at the
reader, `injective`'s
`a_quarter_turn_of_a_wall_is_signed_where_it_leaves_to_one_side_all_along`.
