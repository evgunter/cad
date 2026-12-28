---
id: a-difference-taken-in-another-order-meets-its-own-operand-as-a-coincident-shell
kind: issue
title: The result of a Boolean refuses CoincidentShell when it meets one of its operands again, two unit squares half a side apart included
status: closed
opened: 2026-12-26
closed: 2026-12-27
pr: 11872
priority: P0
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

## Found and closed (2026-12-27)

**It needs no difference and no order.** Two unit squares side by side, one half a side up: `x = a ∪ b`, then `x ∪ a`,
`a ∩ x` and `a − x` refuse. Met with their operands again in all three operations and both ways round, the results of
every pair of two small convex prisms on a grid (1,296 pairs, 34,944 operations) refused so 1,428 times on main at
`8acf6b67f9`.

**The cause.** The operand's shell is uncut there, and it was asked for its side at one point of each vertex, edge and
planar face (`crate::stands::ladder`). The middle of a square's side is a corner of the union, so each point lay on
the boundary, though half of the side is inside. **The order of a join** says where a face's cycle starts, and so
which of the face's points is asked first: this row's pose is one where some starts give a point on the boundary.

**Round shapes refuse so more often.** A square plate with a disc, a half disc or a rounded block, met with its own
operands: 3,237 of 38,808 operations.
**No earlier result is needed**: a unit block united with the cylinder inscribed in it refused.

**The cure.** Where no point finds a side, the shell is asked beside the lines along which it can leave the other
boundary: the edges of the other's faces that rest on the shell's, and the shell's own (`boolean::shell_witness`,
`beside_edges`). From such a line a face runs into the other's material, out of it, or along its boundary. The pose of
this row builds in every turn of the list of `a - a0` (`a_result_meets_its_own_operand_again`).

**What it does not read**: a face that leaves the boundary tangent to it, and a spline face
(`a-shell-that-leaves-the-other-boundary-tangent-to-it-refuses-coincident-shell`). A shell that is the other's, beside
faces on its own planes that only touch it, still refuses, for another cause
(`a-body-met-with-itself-refuses-coincident-shell-where-two-of-its-faces-only-touch`).
