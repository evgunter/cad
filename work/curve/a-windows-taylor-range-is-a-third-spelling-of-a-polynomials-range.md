---
id: a-windows-taylor-range-is-a-third-spelling-of-a-polynomials-range
kind: issue
title: curve_pair's window reads a Taylor range of its own beside the polynomial's range_over and its bounded norm
status: open
opened: 2026-12-13
priority: P3
cost: M
refs: [9165]
---


Filed by `conic/poly-sweep` (PR 9165) on its review's ask (Q1, one home for the windowed range).

A windowed range of a function along a conic is now read in three places:
- `geom::ConicPoly::range_over` (`crates/geom/src/curves/conic/polynomial.rs`): a Taylor interval about the window's middle, every term widened by its bound and the fourth derivative's tail. Because it is symmetric, it loses a minimum near a touch by the curvature's whole reach.
- `geom::Position::norm_over` (`crates/geom/src/curves/conic/polynomial/norm.rs`, PR 9165): the norm of a conic's heights over a window, read as a component at a located parameter and halved to its rounding.
- `curve_pair::pose::window` `local_taylor` (`crates/geom-brep/src/curve_pair/pose/window.rs`, by name): `Taylor::over` on a jet read locally, the window's own Taylor range for the height's and the level's jets.

The row is to decide whether the third should read through the polynomial's range (and `range_over` take the touch-preserving form `norm.rs` uses), or say in its doc why it is a separate reading. It is not a defect found in a verdict: no wrong answer is known from any of the three.
