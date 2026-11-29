---
id: a-ball-and-cylinder-booleans-result-gate-is-mostly-its-ray-readers
kind: issue
title: A ball × cylinder boolean's result gate spends about 18 of its 20 s in check 7's side reader and the structural pass's ray walks, at the default ε in an optimized build
status: open
opened: 2026-11-29
priority: P1
cost: M
---


Found by QUAD's `quad/ball-cylinder-round-zero` lane (2026-11-29), measuring
`work/quad/a-ball-and-cylinder-results-volume-is-a-fifth-of-the-boolean.md`
for the P1 `a-ball-and-cylinder-boolean-costs-seconds-per-op-in-an-optimized-build`.

## Measured

The unit ball ∪ the rod of
`crates/sweep/tests/the_door_reads_seam_regions_as_tier_3_does.rs`
(`ball_poled(1.0, 0, +z)` against `cyl(0.1, 0, r 0.3, z −2..2)`), main
`20dc54cd`, timed alone by a throwaway example on an idle 4-core box,
built at opt-level 2 with debug assertions and overflow checks off and
**`CARGO_INCREMENTAL=0`**. Each stage was timed in-process by temporary
timers in `validate.rs`, not committed. Three runs:

| stage | seconds |
|---|---|
| the whole `union` | 19.8, 22.3, 21.8 |
| check 7's side reader (`plus_v_errors` → `side_reader::side_at_infinity` → `cast_aims`) | 12.8, 15.2, 14.5 |
| the structural pass before check 7 (`structural_via(…, BeforeCertifiedCheck7)`) | 4.9, 5.0, 5.0 |
| the volume's round 0 (`SignCertificate::at_round_zero`) | 0.69, 0.61, 0.67 |

So about 18 of the operation's 20 s are these two readers' ray walks,
and the volume that P1's table priced at a fifth is 3 %. gdb samples of
the main thread put the side reader in `side_reader.rs` `cast_aims` →
`solid_contain.rs` → `ruled_region.rs`/`sphere_region.rs` →
`ray_walk.rs` → `geom_core::ladder`, its leaves in
`pcurve_cache/spline_incidence.rs` and `geom_core::spline::locate`; the
structural pass in `validate.rs` → `one_region.rs` → `contain.rs` →
`sphere_region.rs` → `ray_walk.rs`. Neither stage is in the P1 row's
table of 2026-11-21, which summed to 2.43 s at `afa8184d`. Neither
cost had been bisected when this row was filed.

**The build matters as much as the kernel here.** The same operation
in an incremental build (cargo's dev default, `CARGO_INCREMENTAL` unset)
at the same opt level costs 37–43 s. The side reader then reads 25 s on
one binary and 30 s on another that differs only in code the side reader
never runs. A cost measured on an incremental build is not comparable
across builds.

## What closing it takes

The bisection first, from `afa8184d` (2.43 s) to `20dc54cd` (20 s) with
`CARGO_INCREMENTAL=0`. Then which rays and readers the two stages cast
and why on this body. The ray walks' files are owned by `boxfinish`/`honejoin`
(`side_reader.rs`), `orbit` (`sphere_region.rs`), `planar` (`ray_walk.rs`)
and `inside`/`reachhold` (`contain.rs`), so a fix is probably theirs; this
row stays on SECT's slate beside the P1 it blocks until the bisection
names the change.
