---
id: a-fitted-images-speed-bound-refuses-while-its-rate-box-reads-its-net
kind: issue
title: Pcurve::speed_bound refuses a fitted image while its rate box reads the same net, so the chord pass refuses a fitted pcurve no bound needs to
status: closed
opened: 2026-12-09
priority: P3
cost: E
closed: 2026-12-14
pr: 9245
---


## Finding

Found by lane `embedsmooth/spline-image` (PR 8822's review). PR 8822
wired `Pcurve::rate_box` (`crates/geom-brep/src/pcurve_cache/rate.rs`)
to read a fitted image through its net as it reads a general one
(`Pcurve::General(image) | Pcurve::Fitted(image) => net2_rate_box`),
one net with two provenances. `Pcurve::speed_bound`
(`crates/geom-brep/src/pcurve_cache.rs`, its `Pcurve::Fitted(_) =>
Err(NoSpeedBound::Fitted)` arm; the module docs of
`crates/geom-brep/src/pcurve_cache/speed.rs` say "no bound is wired")
still refuses one, though `speed::general_speeds` reads the same net.

The one-line change (`Pcurve::General(image) | Pcurve::Fitted(image) =>
speed::general_speeds(..)`) was not made there because it moves the
mesh: `mesh::chords`' `no_speed_note` names the `Fitted` refusal as
the chord pass's blocker for a fitted pcurve on a NURBS face, and
`crates/mesh/tests/fitted_refusals.rs`'s
`a_fitted_cache_refuses_typed_at_the_chord_pass_and_in_the_trim_walk`
(arm 1, `CHORD`) pins that refusal to the edge. Wiring it lets a fitted
pcurve through the chord pass to whatever lane is next, retires
`NoSpeedBound::Fitted` (its last producer), and re-asks what arm 1
pins; `speed_rows`' general-speeds row asserts the refusal too.

## What closes it

The arm wired through `speed::general_speeds`, `NoSpeedBound::Fitted`
removed, and the chord arm of `fitted_refusals` re-read: a fitted
NURBS-face pcurve meshing past the chord pass, or refusing at the next
lane with its own note.

## Closed by PR 9245 (an admitted fit is a pcurve arm of its own)

`Pcurve::speed_bound` reads a fit through the net its door admitted, as it reads a stated one. `NoSpeedBound::Fitted` is removed. The mesh's trim walk accepts `Pcurve::Fitted` on a spline chart (`crates/mesh/src/trimmed.rs`). `crates/mesh/tests/fitted_refusals.rs` held only its header and is deleted. Row: topo `pcurves::fitted_arm_rows`, `a_fits_speed_is_read_as_a_stated_nets`.
