---
id: a-narrow-cones-crossing-escalates-its-ruling-tangency-at-the-widest-band
kind: issue
title: A cone's crossing tangency escalates ruling_tangency on some poses at ε 1e-6 and at 1e-12, so its section is not built there
status: open
opened: 2026-12-17
priority: P2
cost: M
---


Filed from `the-r3-march-ends-no-branch-at-a-crossing-tangency` (PR 9559), measured on its probe at ε 1e-6 (run 50179953322) and locally.

The narrow cone of half-angle `0.2` (apex `(−2, ½, ½)`, axis `cos 0.2·x̂ + sin 0.2·n`, with `n` the unit cone's inward normal at `(0, ½, ½)`) is tangent from inside to the 45° cone about `z` at `(0, ½, ½)`, a crossing. At ε 1e-9 and 1e-12 its section is built and its crossing's arcs are carried (`cone_pair_section.rs` `a_cone_pairs_crossing_is_carried_to_it`). At ε 1e-6 the ruling sweep's ceiling over the crossing's core (`ruling.rs` `Ruled::ceiling`, `TANGENCY`) reads `1.3e-6`, in the escalation band, so `pair_section` escalates `ruling_tangency` before any march. Half-angle `0.3` reads `3.1e-6`. At `0.4` and `0.5` the section is built, and the march refuses `SsiError::SeedInNode`: a count witness lies about `0.029` from the crossing, inside the node cube (`node_cube_half` at 1e-6 is about `0.05`). The row pins the escalation at 1e-6.

Whether the ceiling's enclosure can be read tighter over a narrow core, and whether a crossing's cube should be narrower than the apex's reach where the count's witnesses stand near it, are the open questions.

**Widened (PR 9559's fix pass).** The same pair moved rigidly escalates `ruling_tangency` at ε 1e-6 too, in both orders: turned by `0.7` about `(0.3, −0.7, 0.65)`, and turned by `1.3` about `(1, 1, 1)` and moved by `(0.2, 0.1, −0.3)` (`cone_pair_section.rs` `a_moved_cone_pairs_crossing_is_carried_to_it`, probe 50218336119). At 1e-9 and 1e-12 both motions carry, two arcs. A cone × cylinder crossing moved off the frame at 1e-6 refuses its seed in the crossing's guard instead (`a-moved-crossing-pose-refuses-its-seed-in-the-crossings-guard`).

## Merged from `a-crossing-on-the-cone-k-escalates-its-ruling-tangency-at-1e-12` (2026-12-24, tracker clean-up)

The same reading, `Ruled::ceiling` over the crossing's core, at the finest band. The ceiling reads about one zero of the band at both ends, which suggests that it is meant in ε and not in the crossing's own scale.

- Three poses of `crates/sweep/tests/a_rod_crossing_a_cones_side_at_a_tangency.rs` at ε 1e-12: the rod along `z` with `K` moved off every frame (`1.03e-12`), the rod turned `0.6` with both moved (`1.13e-12`), and the rod at `π/3` (`1.33e-12`). All three build at 1e-6 and 1e-9. The rows pin the escalation (`escalates_at_the_finest`).
- PR 9749's review scanned 59 crossing poses in both orders: 58 rows build at 1e-9 and 34 at 1e-12. Among those that escalate: the rod of radius `0.5` at `0.3` and at `0.5` off the generator, and the rod of radius `10` at `0.6`.

Band P2, that row's: it reaches ordinary poses, not only narrow cones.

**2026-12-24 (ONEROUND, `oneround/least-eps-rows`).** At the least admitted
ε, 1.37e-12, the three rod poses' ceilings are under the band. The two moved
rods build
(`the-moved-rods-meets-answer-no-point-within-them-at-the-least-eps`). The
rod at `π/3` escalates its section on another ruling reading,
`RulingRead::CutStraddle` over `[-3.87e-11, 3.26e-11]`, and
`escalates_at_the_finest` pins that.

**2027-01-02 (ONEROUND).** That reading is gone since PR 10976: the rod at `π/3`
has its section at the least ε, and its union stops in the join
(`work/lathe/the-rod-near-a-cones-generator-desyncs-its-join-at-the-least-eps-since-the-leaned-wall.md`).

## An isolated touch too (2026-12-24, the tangent-ruling-clear lane)

The same ceiling reads in band over an isolated touch (a maximum of the discriminant, no crossing) once the pair is moved off the frame (`Placed::oblique`, turned `0.9` about `(0.3, −0.5, 0.8)` and moved by `(0.7, −1.3, 2.1)`): the narrow cone of half-angle `0.3` touching the 45° cone from outside at `(0, 1, 1)` reads `1.31e-6` and `1.01e-6` (the two orders) at ε 1e-6, and the rod of radius `0.3` touching it there reads `1.11e-12` at ε 1e-12; each escalates `ruling_tangency` in every region, and both build unmoved at every ε and moved at the other two (local runs, `crates/geom-brep/tests/a_tangency_the_region_does_not_reach_is_no_verdict.rs`, which checks the escalation and skips the pose).

## Nearly parallel rulings, at every ε (2026-12-25, `scalar/a-cone-pairs-crossing-by-its-closed-form`)

A partner cone tangent to the 45° cone from inside at `(0, ½, ½)`, its apex 2 away along its own ruling, `ω` the angle between the two rulings there, ε 1e-9, main at `213e36fee71`. It is refused at every `ω` tried of 0.1 and below, in both orders:

- `ruling_tangency` first (half-angle 0.2 at `ω` 0.2 and 0.15; 0.6 and π/4 at 0.1 and 0.07 with the 45° cone first), then `ruling_discriminant` down to `ω` 1e-3. At 1e-4 the pose escalates one cone's apex on the other.
- The smallest `ω` that builds in both orders is 0.3 at half-angles 0.2 and 0.6, and 0.2 at π/4. At 0.15 the two wider partners build with the 45° cone first and escalate `ruling_tangency` in the other order, and half-angle 0.6 does so at 0.2 too.

At a tangent pair the discriminant's curvature goes as `ω²`, so the ceiling over the core and the discriminant beside it stay in band over a wider core as the rulings close.
