---
id: a-windowed-tube-whose-circle-touches-its-axis-ends-in-a-name-emission-kernel-defect
kind: issue
title: A windowed tube whose major radius equals its minor radius builds a horn-sheet body that name emission cannot name; support it
status: open
opened: 2026-12-18
priority: P2
cost: M
---


Reported by Ev from the GUI (2026-12-18): a `HollowTube` elbow with
its major radius equal to its minor radius fails with the kernel-defect
sentence. **Ev's ruling (in chat, 2026-12-18): the windowed tube at
`R = r` should be supported, not refused.** It is a valid solid whose
wall meets the spine axis at one apex point, and the workaround of a
major radius a hair above the minor radius is a hack. (First filed
asking for a refusal; re-stated the same day on that ruling.)

## What

The tube doors' own docs say a tube whose circle reaches the axis
refuses at the revolve: "a tube whose circle reaches the axis (`R ≤ r`)
refuses through the revolve's own reading of its arcs and vertices as
[`TubeError::Revolve`]" (`crates/sweep/src/revolve/tube.rs:350`, on
`tube_along_arc`, `:362`; `tube_along_arc_hollow`, `:400`, inherits it).
That holds for a full ring and for `R < r`, and not for a windowed tube
at `R = r`.

At `R = r` the meridian circle touches the axis at one point, the
vertex where the profile's two half-circle pieces meet. A partial
revolve treats an on-axis vertex as ordinary boundary (the axis-contact
case split, `crates/sweep/src/revolve/mod.rs:66`–`77`), and
`classify_segment`'s arc arm refuses an arc that touches the axis only
when NEITHER end is pinned (`crates/sweep/src/revolve/axis.rs:827`).
Each half-arc has one end on the axis, so the revolve admits both and
the body builds a horn sheet (`Surface::Spindle`,
`crates/geom/src/surfaces.rs:239`–`265`; "`R = r` the horn").

Emission then mints one band face per profile piece
(`names::role::band`, `crates/editor-core/src/names/role.rs:1696`), and
the two pieces' bands are seated on one face, which is the
`NamingError::EntityNamed` invariant (`crates/editor-core/src/names/emit.rs:96`,
its sentence at `:745`–`758`). Inferred, not read off the body: the
two half-arcs revolve onto ONE horn-sheet face, so the band rule's
one-face-per-piece assumption breaks. The solid elbow does the same, so
this is not the hollow arm's wall code.

## Reproduction (main 3482a6da, measured 2026-12-18, release build)

A scratch `[[test]]` beside `tests/all.rs`, one node in an
`empty_derived` document, evaluated by
`editor_core::test_support::evaluate_any::<f64>` at `Tol::witness()`:

```rust
Node::HollowTube {
    major_radius: len(0.5),
    window: TubeWindow::Arc { t0: ang(0.0), t1: ang(1.5) },
    minor_radius: len(0.5),
    wall: len(0.125),
}
```

| node | R | r | window | result |
|---|---|---|---|---|
| `HollowTube` (wall 0.125) | 0.5, 1, 2 | = R | `Arc [0, 1.5]` | name emission kernel defect (below) |
| `Tube` | 0.5, 1, 2 | = R | `Arc [0, 1.5]` | the same kernel defect |
| `HollowTube`, `Tube` | 0.5, 1, 2 | = R | `Full` | typed: "a full revolve of loop 0 would pinch at vertex 1 …" |
| `HollowTube`, `Tube` | 0.5 | 0.6 | both | typed: "profile loop 0 vertex 1 lies definitely on the other side of the revolve axis …" |
| `HollowTube`, `Tube` | 0.6 | 0.5 | both | builds |

The windowed `R = r` sentence, verbatim:

> name emission failed: name emission found a kernel bug — an invariant
> it relies on does not hold: the band face over piece 0 of the outer
> circle of this node was seated on a face that the band face over
> piece 1 of the outer circle of this node already names — an entity
> holds one name. There is no way through: this is a kernel defect;
> report it

## Repair shape

- **Name the horn-sheet body.** Make emission name the body the
  revolve already builds: where the profile's two half-circle pieces
  revolve onto one horn-sheet face, the band rule's one-face-per-piece
  assumption does not hold. Decide how that face is named (one band
  over the two-piece run, or a name the role vocabulary does not have
  yet) on BORDERS' ground (`crates/editor-core/src/names/`), announced
  on its log; and check whether a plain partial revolve of a circle
  tangent to its axis reaches the same `EntityNamed` invariant, since
  the fix belongs at the revolve's band naming, not in a tube special
  case.
- **Check the body, not only the name.** Before calling it supported,
  read the built body at `R = r`: tiers 1–3 pass, the apex vertex on the
  axis, mass properties against the elbow's Pappus forms (the wall
  still revolves at `ρ ≥ 0`, so `V = θ·R·πr²` for the solid elbow), and
  that it meshes. Pin the solid and hollow elbows at `R = r` in
  `crates/editor-core/tests/lib_tube_node.rs`.
- **The tube door's doc.** `tube.rs:350` says `R ≤ r` refuses through
  the revolve. That sentence describes code, not ratified text (horn
  sheets are a ratified surface kind, DESIGN.md `[surfaces]`), so it is
  reworded with the change to what is true: `R < r` and a full ring at
  `R = r` refuse through the revolve, a window at `R = r` builds.
- **Out of scope.** `R < r` (the circle crosses the axis) and the full
  ring at `R = r` (every meridian meets at one point, the full revolve's
  non-manifold pinch) keep their typed refusals. Ev asked in chat what
  is wrong with the full ring touching itself around the axis; whether
  the kernel should build it is a question for D1's non-manifold rule,
  not this row.

Related: `carve-refusals-short-of-the-shape-guard` (its merged
`a-partial-revolves-pinch-refusal-names-a-full-revolve`, the
revolve's pinch sentence read from a partial revolve).
