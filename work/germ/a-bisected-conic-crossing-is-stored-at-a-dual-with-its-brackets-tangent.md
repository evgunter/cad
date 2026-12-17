---
id: a-bisected-conic-crossing-is-stored-at-a-dual-with-its-brackets-tangent
kind: issue
title: A bisected conic × quadric or torus crossing is stored at a dual with its bracket's tangent, not the implicit-function tangent
status: closed
opened: 2026-12-02
priority: P1
closed: 2026-12-02
---


## What it is

A conic span against a cylinder, cone, sphere or torus, on the general lane, finds its crossings by bisection at `T`. The sweep then stores the bisected root as a split parameter at a dual with no admit door and no check. The root's tangent is therefore the bracket's: how the span's middle moves, not how the crossing moves. It is a silently wrong sensitivity.

- **The bisection.** `crates/geom-brep/src/piece.rs:15`, `sign_change<T: Real>`, halves `(l, r)` 64 times at `T` and picks each half by `select_le_zero`. The bracket ends are affine in `l` and `r`, so at a dual their tangents are those of `l` and `r`.
- **The root is a bracket end.**
  - `crates/geom-brep/src/half_angle.rs:914`: the walk's `visit` closure.
  - `:934`: it closes each piece by `sign_change`.
  - `:935` and `:949`: it takes `root = nearer((lo, hi))`, one end of the bracket.
  - `:996`: it pushes that root as a `T`. No Newton step at `T` repairs the tangent.
  - The pieces start from `base = (t0 + t1)/2 − π` plus constant shares of the turn (`:878`).
  - Readers: `conic_quadric.rs:394`, `:554` and `circle_torus.rs:451` (`half_angle_roots_past`), and `ellipse_torus.rs` (`certified_subdivision_past`).
- **The store.**
  - `crates/topo/src/boolean/reduce.rs:5911`, `wall_crossing<T: Decide + Bounds>`, calls `curve_face::cross` (`:5926`).
  - It hands the answer to `span_verdict` (`:5956`), which returns `SpanVerdict::Pierce { t, p, at, on }` (`:6022`) for a meeting the face holds.
  - The curved lane turns that into `CurvedEvent::Pierce { t, .. }` (`:3735`), the split parameter.
  - Nothing on that path is bounded `Certifies` or refuses at a dual.

A closed-form crossing (the plane crossing, the line's quadratic and quartic, the conic × quadric first-harmonic core, spiric × plane through the line × torus quartic) carries a true tangent and is not this row.

## The example

A spline edge `C(t)` crosses the plane `z = h`, where `h` is a document variable.
- The crossing solves `F(t, h) = C_z(t) − h = 0`, so the true tangent is `dt/dh = −(∂F/∂h)/F′ = 1/C′_z(t*)`.
- A bracket built by halving from the span's ends, which do not move with `h`, reads `dt/dh = 0`.
- The split vertex then reads `dz/dh = 0` while the plane rises at rate 1.

The conic walk does the same:
- A circle crossing a tilted cylinder of radius `h` reads `dθ/dh = 0`.
- The truth is `2h/F′(θ*)`, with `F` the squared distance to the axis less `h²`.

The composite (spline) arm builds its root the same way, but `classify::stored_crossing` keeps that root from being stored at a dual today. The conic walks have no such guard.

## Evidence

This was found by reading the code (the U4d spline-dual fork, `[ev]` PR 8020). It has not been witnessed by running a dual boolean.

## Settles when

A witness row runs and passes: a plane, cylinder or torus split at `Dual64` by a conic edge on the general lane, with the stored split parameter's tangent checked against finite differences of the `f64` build. Until then:
- if the row reds, the store takes the implicit-function lift (`dt/dp = −(∂F/∂p)/F′(t)`, the value's bits kept);
- or it refuses typed as not implemented, through the one storing door that `[ev]` PR 8020 recommends.

The lift is `a-spline-crossing-at-a-dual-is-not-built`, widened to every searched door.

Signed: (GERM orchestrator)

## 2026-12-02 — closed by U4d (PR 8019)

A bisected crossing is a proposal and holds no `T` (`curve_face::Proposal`), so the sweep cannot store the bracket's end: every storing reader goes through `curve_face::StoresCrossing`, whose dual side keeps the base value's bits and takes the implicit-function tangent. The witness rows are `curve_face::store_rows`: a circle on the general lane across a tilted cylinder whose radius is the variable, and across a torus whose tube radius is, each at `Dual64`, the stored parameter's tangent checked against a closed form and against central differences of the `f64` build. With the lift replaced by the bracket's tangent they red.

Signed: (GERM U4d implementer)
