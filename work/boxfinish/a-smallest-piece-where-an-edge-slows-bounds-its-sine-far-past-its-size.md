---
id: a-smallest-piece-where-an-edge-slows-bounds-its-sine-far-past-its-size
kind: issue
title: Beside a joint where a spline edge slows sharply, the bound on how far two walls lean is up to ten million times too large, so a touch there can read undecided
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Two walls along a spline edge are read piece by piece (`decide_cover`, `crates/geom-brep/src/contact.rs`). A piece's sine is a form over its norms, and `norm_bounds` bounds the quotient by the greatest coefficient of the form over the least of the norms, each over the whole piece. Where the edge's curve runs at a rate near 1 inside a span and near `1e-6` at its end, the smallest piece at that end (halved `DEPTH` times) still holds a change of rate of `1e3` or more, and the bound is loose by a power of it.

**Measured** (2026-12-24, `two_copies_read_the_class_of_their_leave_directions`, whose walls touch exactly): on `CAD_FUZZ_SEED=0x67e0040b4270493d` that piece's sine is about `5e-16` at either end, worked out from the coefficients, and its bound is `6.4e-9`. The bound is a multiple of rounding, so it lands on either side of ε, and an edge and its mirror image round otherwise: one reads the class and the other none. One such pair or more in 7 of 500 runs of 150 pairs at ε = 1e-9, none in 500 at 1e-6, and in 64 of 500 at 1.37e-12, there with crossings as well as touches. No pair read two classes, and none a wrong one.

At the least ε a second cause adds to it: a spline's knot span so short that the edge's rate at its joint is lost to rounding, so the norms' bound from below is zero.

**What it costs.** A smooth or a crossing edge that reads undecided. No body is known to meet it: the drawn edges put control points `1e-6` apart beside ones `1` apart. The test holds an edge and its mirror image to one class only where rounding decides neither (`Copy::owes_its_mirror_its_class`), and `an_edge_that_slows_at_a_joint_reads_no_other_class_either_way` has the slow joint as a fixture.

**A possible cure**, not tried: bound one quotient, `sine²·|C′|²` over `|N₊|²·|N₋|²`, by the greatest ratio of its coefficients. Both are of one degree, and the edge's rate cancels in each ratio. It takes products of a higher degree on every piece, so its cost is measured first.
