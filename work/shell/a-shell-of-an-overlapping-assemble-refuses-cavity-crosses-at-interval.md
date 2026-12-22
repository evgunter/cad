---
id: a-shell-of-an-overlapping-assemble-refuses-cavity-crosses-at-interval
kind: issue
title: A shell of an overlapping assembly builds at f64 and refuses CavityCrosses at Interval, one piece's cavity read against the other's wall
status: closed
opened: 2026-12-06
priority: P1
cost: M
closed: 2026-12-06
pr: 8511
branch: shell/cavity-own-piece
---


## Finding

Measured by EMBEDGATE's probe lane (piece F of
`work/embedgate/an-op-over-an-assembly-answers-only-for-what-it-made.md`),
2026-12-06; pinned in
`crates/editor-core/tests/ops_over_an_overlapping_assemble.rs`
(`a_shell_of_the_crossed_bars_builds_at_f64_and_refuses_at_interval`).

Crossed bars `x` (4 × 1 × 1) and `y` (1 × 4 × 1, from z 0.25), interiors
overlapping at the centre, assembled `x ⊔ y`; `Node::Shell` of the `⊔`
at 0.1, sealed.

- **f64**: builds, two hollows of 4 − 3.8 × 0.8 × 0.8 each (right), the
  `⊔`'s one interference finding kept.
- **Interval**: refuses
  `Shell(CavityCrosses { face: FaceKey(1v1), other: FaceKey(10v1), stations: [(0.4, 5.6e-17), (5.6e-17, 0.15)], distance: 1.2e-16 })`.
- Each bar shelled alone builds at Interval.

The cavity gate (`crates/topo/src/shell.rs`, `CavityCrosses`) reads one
piece's cavity against the other piece's walls, which already crossed in
the operand. The two scalars disagree on a valid op: f64's answer is the
rule's, Interval's is a refusal.

## The rule

Ev, PR 7068: a shell's cavity wall where the pieces already overlapped
is the old overlap; nothing new is said, and the shell is each piece's
(`shell(p ⊔ q)` is `shell(p) ⊔ shell(q)`). The gate should read a
cavity against its own piece only; `ShellNaming::thickened` already maps
solids.

## Closed (2026-12-06, PR 8511)

The cavity gate (`topo::shell::cavity_embedded`) now asks the self-intersection question once per operand solid, over that solid's faces only, following Ev's rule. The crossed bars hollow at f64 and at Interval (`a_shell_of_the_crossed_bars_hollows_each_bar_at_f64_and_at_interval`), and a cavity that crosses its own piece still refuses, whichever piece is grafted first (`shell_cavity_embedded::a_cavity_crossing_its_own_piece_refuses_whichever_piece_is_grafted_first`).

**The finding's premise was wrong.** f64's build was not following the rule: f64 never asks the cavity question at all (`CavityGate::at` reads `clearance_lane()`, which is `None` at f64; `work/embedgate/the-f64-cavity-gate-refuses-thirty-two-valid-shells.md`). The two scalars disagreed because one asked and the other did not. Once f64 starts asking, it reads per solid too.
