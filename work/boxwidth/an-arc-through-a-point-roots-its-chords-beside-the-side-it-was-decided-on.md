---
id: an-arc-through-a-point-roots-its-chords-beside-the-side-it-was-decided-on
kind: issue
title: An arc typed through a point, and an arc fillet's centre split, root a length beside components whose side is decided
status: open
opened: 2026-12-26
priority: P3
cost: M
---

Found by the review of PR 11301, which cures this shape at a tangent arc
(`sugar::split_half_tan_on_side`). A quarter-tangent is read from two
components and a rooted length, after a decision has put `across` on a side. The
root is a magnitude that no form ties to `across`, so over a box on the radius the
stored sweep can hold `|r|` where the rest holds `r`.

- **`path::via_arc`** with `sugar::bulge_from_via`: the side of the chord that the
  through point lies on is decided, and the length is `|d₁|·|d₂|`.
- **An arc carrier's fillet**, `sugar::centre_split` with `split_half_tan_near`:
  the turn is decided, and the chord is rooted inside `across` and `along`
  themselves, so the spelling does not carry over as it stands.

**No document is stopped by it.** The reviewer's pose is the 3 m square, its corner
`(3, 3)` cut by a `Via` arc of radius `1 + s`: from `(3, 2 − s)` through
`(2.4 − 0.6s, 2.2 − 0.8s)` to `(2 − s, 3)`, extruded 1 m. At ε 1e-9 it refuses at
± 1e-5 and at ± 1e-3 on `Gate::LineSpan`, in validation's pair pass
(`profile-validation-reads-its-pairs-through-the-plane-instance`), before the sweep
is read. A corner made by two lines is not of this kind: its length is the literal
one.

**Done when** the pose is run again past the pair pass, and either certifies at
± 1e-3 or has the split read on its side.
