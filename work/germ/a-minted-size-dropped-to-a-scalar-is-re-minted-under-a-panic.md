---
id: a-minted-size-dropped-to-a-scalar-is-re-minted-under-a-panic
kind: issue
title: A size already minted is dropped to its scalar and minted again downstream, where its refusal can only be a panic or an invariant error
status: open
opened: 2026-12-03
priority: P3
cost: M
---


Filed by GERM's `[sizes]` S5 lane (`germ/sizes-s5`, PR 8072 review).

## Measured

A size the kernel already holds as a `geom_core::Size` (a witness's,
or one a decision minted) is read back to its scalar, carried as a
bare `T`, and minted again where a circle is built. The second mint
cannot refuse on any input the first accepted, so each site types its
refusal as a panic or an invariant error, and it is a second place the
fact is decided:

- `sweep::blend::battery::cap_transverse`
  (`crates/sweep/src/blend/battery.rs:2585`): the cap's minor and
  major radii re-minted at `:2607` and `:2613` under
  `BlendError::SurgeryInvariant`.
- The surgery's contact arcs (`crates/sweep/src/blend/surgery.rs:6317`):
  the contact circle's radius re-minted under
  `BlendError::SurgeryInvariant` (PR 8072's deviation 2).
- `sweep::swept::validated_arc_radius`
  (`crates/sweep/src/swept.rs:1661`): a validated profile arc's
  radius, decided positive at `arc_radius` and held raw in
  `geom_core::Arc2`, re-minted under a documented panic
  (`work/germ/a-swept-arcs-radius-is-decided-at-the-profile-and-again-at-its-walls-witness.md`
  is this class's profile instance).

## The fix's shape

Carry the `Size` from the first mint to the circle (a field typed
`Size<T>`, or a witness the reader holds), so the circle's door takes
it and nothing is minted twice; each panic or invariant arm then
retires with no row to keep.

