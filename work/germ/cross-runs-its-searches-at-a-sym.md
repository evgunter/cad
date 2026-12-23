---
id: cross-runs-its-searches-at-a-sym
kind: issue
title: curve_face::cross runs its searches at a Sym, which DESIGN [unrepresentable] excludes
status: open
opened: 2026-12-02
priority: P2
---


## What it is

DESIGN `[unrepresentable]` (`docs/DESIGN.md:215`–`218`) names "a search at a `Sym`" as code with no meaning at that scalar. Its bound must exclude the scalar at compile time.

`curve_face::cross` admits `Sym` anyway:
- It is bounded `T: Decide` (`crates/geom-brep/src/curve_face.rs:704`, `crates/geom-brep/src/curve_face/cross.rs:287`).
- `Sym<T>` implements `Decide` (`crates/geom-core/src/sym.rs:5836`).
- So `Sym` reaches `cross`'s searches:
  - the bisection `piece::sign_change` (`crates/geom-brep/src/piece.rs:15`);
  - `half_angle`'s walk (`crates/geom-brep/src/half_angle.rs:914`);
  - the composite's Bernstein walk (`crates/geom-brep/src/curve_face/composite/walk.rs:165`);
  - `line_patch`.

A value-view bound does not exclude it, since `Sym::Value = Sym`.

Nothing is known to be wrong at run time: no `Sym` caller of `cross` is known to store a searched root. The defect is that a signature claims a meaning it lacks.

## Settles when

Either:
- the searched doors carry a bound that `Sym` does not meet, with one sentence per admitted scalar; or
- the row states the sentence a searched root has at `Sym` (DL5.2: "an opaque unknown once admitted") and DESIGN's example is re-worded in an `[ev]` PR.

Found by the designers of the U4d spline-dual fork (`[ev]` PR 8020), by reading.

Signed: (GERM orchestrator)
