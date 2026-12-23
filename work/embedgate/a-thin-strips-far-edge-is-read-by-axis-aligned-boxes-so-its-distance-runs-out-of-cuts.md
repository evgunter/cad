---
id: a-thin-strips-far-edge-is-read-by-axis-aligned-boxes-so-its-distance-runs-out-of-cuts
kind: issue
title: A thin bowed strip's far edge is read against its spline wall by axis-aligned boxes, so its distance stays at zero from below and the pair refuses BandGap or RunCuts
status: open
opened: 2026-12-23
priority: P1
cost: M
---


## Finding

Five `sweep` tests pass on main and are refused by the gate on a plane cap
beside a spline wall (the landing census's RUNCUTS):
- `mass_props_are_thread_count_invariant::the_session_blocks_bodies_contradict_nothing`
- `mass_props_are_thread_count_invariant::the_walk_matches_the_serial_walk_at_one_and_four_threads`
- `sign_walk_plus_v::a_void_read_off_its_volume_is_refined_past_round_zero`
- `sign_walk_plus_v::the_sign_walk_takes_every_open_solid_past_the_numbers_resolution`
- `sign_walk_plus_v::the_sign_walks_narrower_bracket_holds_the_closed_form`

Traced at the default ε, `f64`, on `85793e605a`. All five now refuse
`BandGap`, where the census read `Budget(RunCuts)`.

**The body** is one shape at two scales, `strip_loft(s, δ)`, `δ/s = 1e-4` and
`1e-3`
(`crates/sweep/tests/common/mod.rs`, `strip_section`): two quarter-circle
arcs `2s` across, one the other moved by `δ`. The part asked is the cap's
far arc, against the wall over its near arc.

| tests | `s` | found distance | true least, `δ/√2` | band |
|---|---:|---:|---:|---:|
| the three of `sign_walk_plus_v` | 1e-3 | `(0, 7.149e-8)` | 7.07e-8 | 1e-8 |
| the two of `mass_props_…` | 1e3 | `(0, 0.71507)` | 0.7071 | 1e-8 |

**The bodies are valid there:** the two arcs stand 7 bands apart in the one
and 7e7 bands in the other.

**The exit** is `topo::clearance::part_distance`'s bracket. It reads a pair
from below by `separation(&piece.enc, &cell.enc)`, the gap of two
axis-aligned boxes. The arcs run at up to 45° to the axes, so two boxes part
only once each is shorter than about the strip's width. The arc is about
3e4 and 3e3 widths long, against `RUN_CUTS = 4096` cuts shared between the
arc and the wall's cells. The lower end is still 0 when
the reading stops:
- at `STALL_CUTS = 256` idle cuts it answers `Read::AtBand`, reported as
  `BandGap`;
- with the stall off (measured on one, `…narrower_bracket…`) it refuses
  `Budget { RunCuts { 4096 } }`.

So the stall changed the refusal's name, not its cause. The stall is the
case
`main-s-share-nothing-bracket-refuses-band-gap-inside-the-gates-at-rest-question-on-two-valid-bodies`
asks about, reached here through a part's ask: an upper end past the band
is refused as in the band. Walking on would not certify these.

## What a fix needs

A lower bound that follows the arc: the gap across the piece's own chord,
less the bulge of the two pieces. A bulge falls as the square of a piece's
length, so about a hundred pieces would do where boxes need tens of
thousands (an estimate, not measured). Not built.
