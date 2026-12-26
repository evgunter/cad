---
id: a-speed-that-holds-over-a-run-is-proved-in-two-places
kind: issue
title: That a carrier's speed holds over a run is proved in two places
status: open
opened: 2026-12-24
priority: P4
cost: E
---

Two sites prove that a carrier keeps a share of its speed at a parameter over a run about it, from the bound on `|C''|` over the run (`geom::carrier_speed::accel_hi_over`):

- `Curve3::one_way` (`crates/geom/src/curves/on_carrier.rs`), over a run of parameters it is given: `|C'|/4 > A·(b - a)`;
- `Read::near` (`crates/geom-brep/src/curve_pair/walk.rs`), over the run that holds `reach` metres: `(|C'|/2)² > A·reach`.

They are one inequality, `share·|C'| > A·W`. PR 10371 did not join them: the second finds `W` from the speed itself, `W = reach/(share·|C'|)`, and multiplies through by the share of the speed so that it divides by nothing undecided. It also reads the speed from one side at a span's end, where the first reads the two-sided one.

**Done when** one function in `carrier_speed` takes the speed, the run and the share, and hands back the margin and the bound that both read, or this row says why it cannot.
