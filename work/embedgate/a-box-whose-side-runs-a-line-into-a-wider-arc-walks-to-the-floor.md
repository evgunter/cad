---
id: a-box-whose-side-runs-a-line-into-a-wider-arc-walks-to-the-floor
kind: issue
title: A cut whose side runs a line into an arc wider than the fillet's walks 40 levels to refuse, where it refused at once
status: open
opened: 2026-12-28
priority: P2
---

## Finding

- **`A`**: the square `[-1, 1]²` with its `(+, +)` corner rounded by `r = 0.2`, extruded over `z` in `[0, 1]`.
- **`B`**: a prism over `z` in `[0.5, 1.5]` with sides `x = 0.5`, `y = 0.4` and `x = 1.2`, whose top is `y = 1` for `x < 0.8` and falls from there to `(1.2, 0.6)` along a quarter arc of radius 0.4, tangent at the end of the fillet's ruling.

`B ∖ A` refuses at that vertex. Before PR 12044 it took 0.4 s, `TangentContact` with `AgainstTheParting`. With it, it takes 189 s, `Uncertified` with `Departure`, 40 levels deep (PR 12044's review, one run at ε 1e-9 on a loaded machine).

The first refusal named a bend the body does not have: tier 3's fact is the arc's, and `into_corner_apart` (`crates/topo/src/injective.rs`) read the bend along the line that the corner is presented by. Since PR 12044 a curved edge's fact certifies and refuses nothing, so the pair goes on to arms that do not part it, and is split to the floor.

Neither answer certifies the pair. Whether the body is valid was not worked out in the review.

## Fix

A reading that decides the pair: along the arc itself, as `rim_read_on` and `halves_part` do on the gate's branch. Or an early end, where a cell about the vertex at the band's width is no better than the one asked.

## Done when

`B ∖ A` is certified, or refused in seconds, naming the vertex and its true cause.
