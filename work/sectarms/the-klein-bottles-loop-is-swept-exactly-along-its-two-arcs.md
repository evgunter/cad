---
id: the-klein-bottles-loop-is-swept-exactly-along-its-two-arcs
kind: unit
title: The Klein bottle's loop is swept exactly along its two arcs, by path_sweep, and not fitted through 13 stations
status: closed
opened: 2026-12-23
priority: P1
cost: M
branch: sectarms/klein-loop-exact
pr: 10224
closed: 2026-12-23
---

Ev, 2026-12-23, on PR 10012: "it seems like the way the klein bottle is
lofted is pretty busted and should probably be rethought".

The loop's spine is two arcs in one plane (270° and 90°, radius 1.2 m).
`demos/tour/src/klein.rs` sweeps the annulus along it by `sweep_body`, a fit
through 13 stations, which leaves the neck 1.24° off and strays from the
spine by up to about 18 mm
(`work/lathe/a-fitted-sweep-strays-from-its-path-and-says-nothing.md`).
`sweep::path_sweep` (PR 8475, after the scene was written) sweeps a planar
chain of lines and arcs exactly, into pieces of torus.

## Done when

- The scene's loop is built by `path_sweep`. It is tangent to the neck all
  the way round the rim, and its volume is Pappus's to rounding.
- Walls 3 and 4 (the two joins) are measured on it at the three ε. Each
  builds, or is pinned at its honest stop with a tracker row for it.
- The lofted loop stays as a test fixture where it guards something: a
  spline wall that is tangent to a cylinder's rim at a point, and touches
  its surface again past the face (PRs 10021 and 10060).
- The scene's findings say what is true now.

## As built (PR 10224)

The loop is `path_sweep`'s, tangent to both rims all round, its volume
Pappus's to 1e-12 relative. Walls 3 and 4 refuse at the three ε on one
near-tangent pair of whole tori, and wait on
`work/sectarms/the-interior-loop-guard-reads-two-whole-tori-where-the-faces-are-far-apart.md`.
The lofted loop is the test fixture `rim_tangent_loft`
(`demos/tour/tests/common/rim_tangent_loft.rs`).
