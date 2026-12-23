---
id: a-trimmed-face-windowed-at-a-round-recomputes-its-area-at-that-round
kind: issue
title: The trimmed lane takes its area once at a call's first round, so a one-round window recomputes it at that round's chords: sign walks pay 66 s where the schedule pays 2.4 s, and the width differs from the schedule's
status: closed
opened: 2026-10-22
closed: 2026-12-22
priority: P2
cost: M
---


Measured by the measurement-door unit A lane on main `8513607169` (release, ε = 1e-9), 2026-10-22.

In `props/quad/trimmed.rs`, `trimmed_patch_face_rounds` computes the face's area once, at the first round of the window it is called with. A one-round window `RoundWindow::at(r)` (topo's sign walk, `PastTarget::refine`) therefore recomputes the area at round r's chords:
- round 6 costs 66 s windowed against 2.4 s inside a whole-schedule call;
- the width differs: round 1's `width_len` is 4.4466e-3 windowed against 4.4565e-3 in-schedule.

So `SignCertificate::refine_to_target`'s claim to be bit-identical to `mass_properties` does not hold for trimmed faces.

Owed: the area is a function of the face, not of the window. Hold it across windows, or compute it once per face. Then pin windowed-equals-scheduled bits on a trimmed face. The measurement door's unit B (`docs/QUAD-MEASURE-SPEC.md`) owns the face state across windows (R11), so sequence this with it.

## Re-checked on main `9267d3ae` (QUAD tracker sweep, 2026-10-27)

Still holds. `trimmed_patch_face_rounds`
(`crates/geom-brep/src/props/quad/trimmed.rs:1480`) still takes the area
at the entering round (`area_at_first`, and the comment at `:1580`).
Windowed callers still enter one round at a time: `walk_set` in
`crates/topo/src/props.rs:877` resumes every refinable face with
`RoundWindow::at(round)`. `SignCertificate::refine_to_target` is gone
(PR 5741), and PR 5628 already gave up the claim that a continuation is
bit-identical to `mass_properties`. So the owed pin is now "a sign walk's
trimmed face reads the schedule's area". The cost half (66 s against
2.4 s at round 6) was not re-measured. FaceRun is one state now (R11,
PR 5628), but it holds no area across windows.

## The share, and the price (2026-12-21, PR 9425)

Still holds: the area is taken once per call, at the entering round's
chords, so a one-round window re-takes it. PR 9425 makes that pass
cheap where the share settles (each chord's share of 64 `u` cells, not
64 × 64 cells a chord: a brick face's 8.2 s became 0.19 s), and charges
it to every entry (`Run::charge_entry`). `LaneRun::next_cost` therefore
carries it, and a walk sees the re-take in the face's price. Pricing
the waste makes it honest, not smaller: at low rounds the entry is most
of what a trimmed face's refinement costs (PR 9425's review read 8.6×
round 0's cost on the slab wall). Holding the area across windows
remains the fix. The read still grows with the chord count (every chord
keeps a column), so the windowed width still differs from the
schedule's.

## Closed (2026-12-22, PR PR2NUM)

The area is per-face state (Ev's decision on PR 9765). `climb_area` reads it at levels `ℓ = 0, 1, …`, where level ℓ is the polygon at `IMAGE_INIT_PIECES · 2^ℓ` pieces an image. That piece count is a function of the level, not of the round, so the area no longer depends on which round a window enters at. It is refined against the one decision production reads it for, the convergence meter's lever (`hi ≤ 3·lo`, `lever_met`). A level is taken only where the part a level halves could bring the lever in reach and the budget admits it. Its reads and its polygon's build are charged through `Run::charge_entry`. The result is returned on `LaneRun::held` as a `HeldArea`. topo keeps it in `FaceState::Quad { held, .. }` (`FaceRun::held`), and a batch walk resumes the face with `FaceRead::Resume(window, held)`. A held settled area is reused with no read, and `next_cost` charges a resuming caller nothing for it.

The pin is `the_area_is_the_faces_not_the_windows`. On a (2, 1) 1:7:1 face, a whole-schedule call, a fresh one-round window at round 3, and a window handed the schedule's held area all read the same area to the bit, and the resumed window spends less than the fresh one.
