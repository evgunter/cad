---
id: a-windowed-tube-whose-circle-touches-its-axis-ends-in-a-name-emission-kernel-defect
kind: issue
title: A windowed tube whose major radius equals its minor radius builds past its door and ends in a name-emission kernel defect, not a typed refusal
status: open
opened: 2026-12-18
priority: P2
cost: M
---


Reported by Ev from the GUI (2026-12-18): a `HollowTube` elbow with
its major radius equal to its minor radius fails with the kernel-defect
sentence. Ev's reading: `R = r` is invalid input and should be refused,
but it should not reach name emission or tell the author to report a
kernel defect.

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

- **The door.** Make the tube doors' documented contract true: decide
  `R − r` on the run's band before anything is minted, as the wall's
  three margins are (`tube.rs`'s `build`), and refuse `Zero | Negative`
  with a typed `TubeError` whose sentence says the tube's circle reaches
  its spine axis and whose recourse is a major radius above the minor
  radius. Its in-band arm escalates with a named `TubeDecision`, like
  the others. That also gives the full ring and `R < r` the tube's own
  words in place of the revolve's pinch and across-the-axis sentences,
  whose recourses (lay the stretch along the axis, use a partial
  revolve, move the profile) are not levers a tube author has.
- **Emission, to check rather than assume.** Whether a plain revolve
  whose profile puts two pieces on one horn sheet reaches the same
  `EntityNamed` invariant. If it does, that is a naming gap on BORDERS'
  ground (`crates/editor-core/src/names/`) and wants its own row there;
  the tube refusal alone does not close it.

Related: `a-partial-revolves-pinch-refusal-names-a-full-revolve` (the
revolve's pinch sentence read from a partial revolve).
