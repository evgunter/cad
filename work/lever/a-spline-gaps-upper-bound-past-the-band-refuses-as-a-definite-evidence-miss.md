---
id: a-spline-gaps-upper-bound-past-the-band-refuses-as-a-definite-evidence-miss
kind: issue
title: step-import's spline gap is an upper bound, and past the band it refuses as a definite evidence miss
status: closed
opened: 2026-12-19
closed: 2026-12-24
priority: P3
cost: M
---


`crates/step-import/src/build.rs:1544` `spline_gap` returns a projection run's best iterate's distance: a point of the carrier, so an upper bound on the point's distance from it (a wrong branch or a stopped run reads larger than the truth). Its callers (`gap_to` → `held_gap`, `description_gap`, the section's nearest component) decide it at the file's band, and `FileBand::agree` (`crates/step-import/src/interpret.rs:466`) ends a reading past the band as `Refusal::EvidenceMiss`, "the file's statements miss each other by … past the band": a definite miss. An upper bound past the band proves no miss; DESIGN `[tolerance.recourse]` (iv) reads such a value on its undecided arm.

It predates PR 9446 (base read a failed projection as `f64::INFINITY`, also definite) and that PR left it as it was (review MINOR 5). It is not fixed there because the fix is not local: `Refusal` has no arm for "undecided, past the band, from a bound above" (`MissInBand` says the miss lies in the band), so ending it undecided means a new public `Refusal` variant with its payload, ending and levers, and the step-import refusal rows that match on the variants.

Done when: a spline gap past the band refuses on an undecided arm that names the reading as a bound from above (or the gap is read at a scalar that bounds it from both sides), with a row whose point is off the built carrier only by a wrong-branch projection.

- 2026-12-22: moved from ONEROUND (`work/oneround/`) to LEVER by `git mv`, id unchanged, when ONEROUND split along its question (Ev, in chat, 2026-12-22).

## Closed 2026-12-24

By `exch/printed-on-built` (PR 10536), the second way: the gap is read from
both sides. `spline_gap`, `gap_to`, `held_gap` and `description_gap` are gone.
A point's distance from a carrier is `geom::NearestOn`'s, and a printed
trim's is `stand_off`'s; each has a certified lower bound, and only that
bound ends a reading as a miss. A distance proved neither within the band
nor past it refuses not-yet-supported, so no `Refusal` variant was needed.
The rows are `stand_off::tests::copies_of_curves_that_double_back_are_read_on_their_own_stretch`,
whose built curves drew a foot on the wrong branch, and the fuzzer beside it.
