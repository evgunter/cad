---
id: a-drafted-cups-corner-ball-is-not-parted-from-the-drafted-wall-it-touches-at-one-vertex
kind: issue
title: A drafted cup's rounded floor refuses the embedding question: a corner's ball and a drafted wall that it touches at the one vertex they share walk to the depth floor
status: dispatched
opened: 2026-12-30
priority: P0
cost: M
---


**No wrong answer today**: the bodies are valid and shell. It stands in the way of
`work/shell/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`, which would ask this question of every
shell at `f64`, and is one of the two shapes of valid body that would then be refused.

## Finding

`shell_drafted_cup::a_drafted_cup_with_a_rounded_floor_shells_at_every_size` (`crates/sweep/tests/shell_drafted_cup.rs`),
its cavities asked at `f64` and ε 1e-9: all 12 are refused, at drafts of -5 and 15 degrees, at sizes 0.06, 2 and 60, at both
thicknesses. Each takes 1 to 2 s.

    Uncertified { a: FaceKey(3v11), b: FaceKey(15v3), shared: Vertex(VertexKey(25v1)), arm: Departure, spent: Some(40) }

`a` is the ball that rounds a corner of the cup's floor, and `b` a drafted flat wall. They share that vertex alone, and the ball is
tangent to the wall there: the round along the floor's edge runs out between them. The same cup with a sharp floor
(`a_drafted_cup_with_rounded_corners_shells_at_every_size`, 30 asks) is `Embedded`.

## Tried

The same twelve refuse with the same receipts on the heads of three open PRs, each with the shell's question asked in a local build:
PR 10175 (all twelve), PR 12061 at 15af22d12c7 and PR 10475 at 137098921cd (twelve counted, receipts not compared).

## Reproduce

On `shell/cavity-gate-measure`, which has the switch:

    CAVITY_GATE=on cargo test -p sweep --test all -- --exact \
      shell_drafted_cup::a_drafted_cup_with_a_rounded_floor_shells_at_every_size
