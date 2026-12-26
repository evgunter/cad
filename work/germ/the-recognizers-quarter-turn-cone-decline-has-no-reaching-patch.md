---
id: the-recognizers-quarter-turn-cone-decline-has-no-reaching-patch
kind: issue
title: The cone estimator's quarter-turn decline is reached by no patch: its slope is the rounding of a dot product
status: open
opened: 2026-12-02
priority: P3
cost: E
---

## Since the cone holds its slope

The decline that this row describes is gone. A cone stores `tan α`
(`geom::ConeSlope`), so the estimator mints its slope with no
arctangent, `estimate_cone` answers `None` where the mint refuses, and no
`IllConditioned` carries a cone's margin. The mint now refuses only a
slope of `2^52` or more, about where the old one did. What follows is
the row as it was found.

## What

GERM `[sizes]` S4 (PR 8014) made the STEP recognizer's cone estimator
mint its half-angle: `estimate_cone` (`crates/step-import/src/recognize.rs:662`)
reads the slope `tan α = Δρ/Δh` off two curvature samples and declines,
`Recognition::IllConditioned { kind: Cone, margin }`, where
`HalfAngle::new(atan(slope))` refuses. Since the slope is positive and
finite by then, that refusal is `Right` alone: `atan` rounds to
`RIGHT`, which `atan` does from `slope ≈ 5.805e15` (glibc; `1.6e16` is `1/(π/2 − RIGHT)`, where the true `atan` passes `RIGHT`). The margin is the samples'
separation along the axis, `|h₂ − h₀|` (`:687`).

No row reaches that decline, and mutant J (the decline returns
`Ok(None)`, so the patch reads `StaysNurbs`) survives every
step-import row.

## Why no patch reaches it

- **The slope it needs is rounding.** `slope ≥ 5.8e15` says `|Δh|` is
  at most ~1.7e-16 of the radial run `Δρ`. `Δh` is a dot product of the
  samples' difference with the estimated axis, whose own rounding is
  about `2⁻⁵³·|Δp|` ≈ 1.1e-16 of that run, the same order. The decline therefore
  fires only where the computed `Δh` is below one rounding of the
  product that computes it: the true geometry of the patch does not
  decide it.
- **And far earlier** (the S4 fix pass's review): `Δh` is already pure
  rounding once the slope passes about `1e8·√(Δρ/ρ₀)`, far below the
  `atan` threshold, so no slope the estimator reads near it reflects
  the patch.
- **The axis is no better.** On a cone that steep the larger principal
  curvature is `cos α / ρ` ≈ 1.7e-16/ρ, so its centre (`curvature_at`,
  `CurvatureSample::centre`) lies ~5.8e15·ρ along the normal, and the
  axis is the direction between two such centres. Its error in angle is
  of the order of the rounding of those centres relative to their
  separation, again ~1e-16, which moves `Δh` by as much as it is.
- **The plane is tried first.** Such a patch departs from its best plane
  by `Δρ / slope`, under ε_in for any run under ~1e10 m, so
  `try_plane` (`:336`) promotes it as a plane before the cone
  estimator runs.
- **Probed.** S4's implementer built frustum nets of slope 1e6 to 1e17:
  at 1e6 the candidate mints and promotes; from 1e9 up `curvature_at`
  returns no pose (a vanishing curvature) or the plane promotes first.
  No net reached the mint's refusal.

## What would close it

Either a patch shown to reach the decline (then a row pins the
`IllConditioned` answer and its margin, killing mutant J), or the
decline typed as the invariant it is: `HalfAngle::new` on a positive
finite slope whose patch the plane did not promote is expected not to
refuse, and an `expect` naming that would replace the `Err` arm. The
second is a change to the estimator's contract (the field `margin` on
`IllConditioned` then never carries a cone's), so it is left to the
`[sizes]` program rather than made in the fix pass.
