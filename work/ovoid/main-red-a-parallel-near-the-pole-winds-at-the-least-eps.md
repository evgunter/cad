---
id: main-red-a-parallel-near-the-pole-winds-at-the-least-eps
kind: issue
title: Main is red at the least ε: a small parallel near a sphere's pole winds where its row expects that it does not
status: closed
opened: 2026-12-27
closed: 2026-12-27
priority: P1
cost: E
---

`geom-brep pcurve_cache::envelope_lemma_fuzz::a_zero_winding_parallel_near_the_pole_is_bounded` fails at
ε 1.37e-12 and passes at 1e-9 and 1e-6. It panics on its own premise, `Derivation::SphereParallel { beta: 0 }`,
with `SphereParallel { beta: 1 }`. Seen by the kernel job of PR 11872 (161276545608, on main df451704e1a, a PR that
touches nothing in `geom-brep`). The same row passed at all three ε on main 0f3f16624b7 (161264663832).

**Cause, by reading.** PR 11690 changed the lever of a parallel's `ChartClass::Orientation` in `derive_class_zero`
(`crates/geom-brep/src/pcurve_cache.rs`) from the sphere's radius to the parallel's own, so the margin is that
radius itself. The row's circles have the radius `3.3246718371187426e-11`
(`crates/geom-brep/src/pcurve_cache/envelope_lemma_fuzz.rs`), which is past the escalation width of 1.37e-11 at this
ε. They wind now, and by the new lever that is right.

**Closes when** the row poses a circle whose own radius is inside the zero band at the ε that it runs at, still near
the pole, and still goes red under the fault that it was written for (the image's radius read as `√(R² − h²)`, off by
up to `ε·R²/ρ`).

- 2026-12-27 — **Closed.** The cause is as read. The row's circle has a tenth of the band's zero for its radius, so it winds zero at every ε. With the image's radius read as `√(R² − h²)` again, the row goes red at 1.37e-12, 1e-9 and 1e-6; as the code stands it passes at all three.
