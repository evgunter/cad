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

**A near run does not fit as it is.** `geom_brep::NearRun` reads an edge
against edges and vertices, and the ask already reads the far arc against
the wall's boundary with it, which clears. What is left is the wall's
interior. `by_placement` would settle that from the cleared trim, but it
needs a carrier with a closed-form distance, which a spline has not.

**Measured on a prototype** (not on this branch's code): the gap between a
piece and a spline cell read along the cell's middle normal, each by its
mean value over its own extent (`C'` over the piece, `S_u` and `S_v` over
the cell). It under-reads by the square of the lengths. A normal chosen
badly costs a bound, never a wrong one. At the default ε, `f64`:

| tests | with the bound, stall at 256 | time | time with the gate's refusal passed over |
|---|---|---:|---:|
| `the_session_blocks_bodies_…` | passes | 145 s | 144 s |
| `the_walk_matches_…` | passes | 246 s | 245 s |
| `the_sign_walks_narrower_bracket_…` | `BandGap` still | 4.5 s | 3.1 s |
| `the_sign_walk_takes_every_…` | `BandGap` still | 10.0 s | 6.6 s |
| `a_void_read_off_its_volume_…` | `BandGap` still | 4.9 s | 3.5 s |

The times of the last three are at a stall of 512, where all three pass. The
first of them also passes at 768 and 1024, and refuses at 384. Its asks clear
in 1102 to 1765 cuts, under `RUN_CUTS`. They stall because a cut counts as
idle until a half's lower end rises above zero, and on this strip a few
hundred are needed before any does.

## Open

How the stall should count a cut whose bound improves while it is still
below zero: a larger constant, or the bound kept with its sign. Both change
what a part at the band costs before it refuses, so neither is taken here.
