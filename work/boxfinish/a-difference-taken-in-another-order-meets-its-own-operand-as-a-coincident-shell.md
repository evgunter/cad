---
id: a-difference-taken-in-another-order-meets-its-own-operand-as-a-coincident-shell
kind: issue
title: A Boolean of a difference with its own operand refuses CoincidentShell under some orders of the difference's join
status: open
opened: 2026-12-26
priority: P1
cost: M
---

**Found** by the review of PR 11263, and traced to the order on main by its
author. `ring_hunt` is the review's generator, on
`review/ring-goes-with-its-partner`. `f64`, default ε.

**The pose** (`ring_hunt holes 195`, without its turn of 1.1 about `z`):

    // Prisms along z: corners, z. Every side is straight.
    let a = ([(0., 0.5), (4., 0.5), (4., 4.5), (0., 4.5)], (0.0, 1.0));
    let a0 = ([(1., 1.), (1.5, 1.), (1., 1.5)], (-2.0, 5.0));
    let a1 = ([(0.5, 1.5), (1., 2.), (0.5, 2.5), (0., 2.)], (-2.0, 5.0));
    let b = ([(1., 1.), (4., 1.), (4., 4.), (1., 4.)], (0.0, 1.0));
    let b0 = ([(2.5, 2.), (3., 2.5), (2.5, 3.), (2., 2.5)], (-2.0, 5.0));
    let b1 = ([(2., 1.5), (2.5, 2.), (2., 2.5), (1.5, 2.)], (-2.0, 5.0));
    let b2 = ([(3., 1.5), (3.5, 2.), (3., 2.5), (2.5, 2.)], (0.0, 1.0));
    let first = a - a0 - a1;
    let x = first - (b - b0 - b1 + b2);
    // x ∩ first, x - first and first ∪ x.

Each of the three refuses `CoincidentShell { orientation: Same }`, or builds
(`x ∩ first` is `x`, of volume 7.5), by the order in which **`a - a0`** joined
its segments. On main at 0b99715ad7 they build in the list's own order and
refuse with that one list turned on by 2 or by 5 (`topo::join_segments_in_order`,
PR 11156's hook, planted there). With PRs 11156, 11167 and 11263 they refuse in
the list's own order and build with it turned on by 1, 2 or 7. No turn of a
later step's list changes either.

**So two bodies that are one solid, built in two orders, are not one to what
reads them next.** What in `a - a0` differs is not read yet: the arena order of
its cells, or which surface records its faces share
(`which-of-two-seam-pieces-a-spheres-annulus-keeps-follows-how-the-sketch-was-started`
holds two such differences).

**Done when** the three operations build in every turn of every step's list.
