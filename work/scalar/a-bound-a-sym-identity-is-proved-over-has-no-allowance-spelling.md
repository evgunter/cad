---
id: a-bound-a-sym-identity-is-proved-over-has-no-allowance-spelling
kind: issue
title: Two bounds keep a T because their Sym proof needs a shape no allowance door spells, a constant factor and a hull of two bounds
status: closed
opened: 2026-11-20
priority: P2
cost: M
closed: 2026-12-25
pr: 10934
---

Found building `a-bound-to-decide-against-never-becomes-a-t` (DL5.2, `crates/geom-core/README.md`). Restated after that unit's fix pass. DL5.2's letter answers both sites ("never becomes a `T`"). What is open is a door that reproduces their proof.

## What

Each margin door that takes an `f64` (`Margin::less`, `less_floored`, `levered_at`, `bound_levered`, `metered_bound`, `bound`) forms the margin at the decision with the operations of the bound's `from_computed` spelling. At `Sym` that makes the bound an unknown. A form's zero therefore survives a product with it and is lost by a sum with it, exactly as before. Two sites prove through something else, so neither door fits them:

- `editor-core/src/coincide/replay.rs` `swept_along` levers a component at `Lever::unsourced(T::from_f64(pow2))`, the power of two at or above a decided pair's reach (`from-f64-sites.tsv`, `constant`). The proof rests on that factor being a literal. Its own comment says an opaque factor keeps the product from discharging at the door's budget. `levered_at` would give the opaque factor, so the site waits on `from-f64-is-split-by-where-the-number-comes-from`, which owns constants of the model.
- `edge_nurbs::limb2_enclosure_as` (`crates/geom-brep/src/edge_nurbs.rs`, through `identity_bracket` since PR 9656) builds `T::from_computed(floor).enclosure_hull(T::from_computed(upper)).free_identity(identity)`. The margin is the hull of two bounds, with no reading in `T`, and at `Sym` its node is the residual identity over a free parameter (`scripts/gates/free-identity-allowlist.sh`). One reading plus one allowance does not express a hull of two bounds that carries an identity.
- `edge_nurbs::tangent_touch_limb` (`crates/geom-brep/src/edge_nurbs.rs`), the same shape since PR 9656: the touch's certified enclosure `[lo, hi]` hulled into `T`, carrying the carrier-on-both-operands residual as its identity. Limb 2's site and this one are now one spelling, `edge_nurbs::identity_bracket`, so this half of the row is one site, not two; the door it waits for would serve it unchanged.

## The change

For `replay.rs`: a door for a positive constant factor of the model, once the `from_f64` split says what one is. For limb 2 and the touch: a margin door for a bracket of two bounds with an identity (`Margin::bracket(floor, upper).free_identity(..)`), decided at the scalar as the hull is today.

## `swept_along` needs no literal, 2026-12-25

Measured for `scalar/held-is-arithmetic-over-a-bound`: both levers, the
power of two as a constant and `Margin::levered_at` over the reach itself,
read on every component that the rows of `intent_s6_c_trace`,
`intent_s6_d_tangency` and `intent_s6_e_traced_on_a_face` ask. 37
components in 13 rows; 33 discharge under both levers and 4 under
neither, one for one. A sine whose form is zero stays zero under an
unknown factor, so the first bullet's premise does not hold at this site,
and it takes the allowance. Not read: the rows of `coincidence_door` that
a 280 s run did not reach.

Main has re-written the components since (`axis.x - axis.z * (by.x / by.z)`),
so both levers were read again on that form: 278 components, 141 proved
under both and 137 under neither, one for one. They are the rows of the
same three files and of `a_leaning_extrude`, and a boss on a frame turned
about its own x or y and slid back to the wall's axis, by 16 typed angles
and 11 fractions of a turn, each spelled four ways, wherever that scene
finds its one tangency. The largest `|by.x / by.z|` read is `tan(1.55)`,
48, which neither lever proves; the largest proved is at a fifth of a turn,
3.1, by both. The reaches run from 0.97 to 21.

## The two hulls are done, 2026-12-25

Limb 2 and the tangent touch decide on `Margin::free_identity(lo, hi,
identity)` (`crates/geom-core/src/predicate.rs`): two `f64` bounds and the
identity, whose hull is formed inside the door and decided as one number,
as `edge_nurbs::identity_bracket` was. That function is gone, and
`TouchMargin::Scalar` holds the margin, so no caller holds the hull as a
`T`.

`swept_along` (`crates/editor-core/src/coincide/replay.rs`) is done too: its
lever is `Margin::levered_at`, as measured above.

## Closed by PR 10934

Neither bound keeps a `T`: the two hulls are `Margin::free_identity`'s, and
`swept_along` levers at its reach through `Margin::levered_at`.
