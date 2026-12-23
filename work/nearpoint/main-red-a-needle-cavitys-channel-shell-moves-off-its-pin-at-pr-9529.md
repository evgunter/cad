---
id: main-red-a-needle-cavitys-channel-shell-moves-off-its-pin-at-pr-9529
kind: issue
title: Main red (slow set, default ε): a_needle_cavity_builds_at_every_definite_width reads its channel's shell off its pin since PR 9529
status: closed
closed: 2026-12-23
opened: 2026-12-20
priority: P2
---


## Finding

Found by BOXFINISH's nightly-1220 lane (`boxfinish/nightly-1220`),
triaging nightly run 50585610945 on `3cee88e99a`.

`topo::all`
`shell_role_reader::a_needle_cavity_builds_at_every_definite_width_and_holds_it_as_a_void`
(`crates/topo/tests/shell_role_reader.rs`, the shell pin near line 705)
is red at the default ε: the 10.5ε channel's `f64` shell volume reads
−1.0717e-16 against its pin −1.0308e-16. First lines:

```
brick ∖ slab ∪ fill leaving a 10.5ε channel, tilt 0, Moved, at ε 1e-9: the channel's shell reads -1.030803901344934e-16 as pinned, got -1.0717441425861982e-16
```

The value is a rounding-sized volume of a needle channel; its move
is 4 %, inside the spread
`work/onedoor/a-needle-channels-f64-shell-volume-rounds-by-up-to-8-6-percent-at-eps-1e-9-since-pr-6505.md`
already measured for this channel. Priority P2 for that reason: it
reads as a pin of no consequence, but the owner says so.

## The merge

**PR 9529 (`nearpoint/closed-loops`, merge `361a528204`).** Hosted
`probe.yml`, default ε, slow set: green at `e579735040` (run
50619544242; only a `[skip ci]` render commit lies between it and the
merge's first parent), red at the merge (run 50618180075), and red at
every later merge probed and on main `984fda1259` (run 50615719682).

## Reproduce

```
cargo nextest run --profile ci -p topo --ignore-default-filter \
  -E 'binary_id(topo::all) & test(a_needle_cavity_builds_at_every_definite_width)'
```

## Closed: the new reading is nearer the truth, and the pin is gone (2026-12-23)

Still red on main `08d1119f6`. The build did not change; the rounding
of the `f64` sum did. PR 9529 adds each vertex's closure segments to a
face's vector area, takes the anchor over stored vertex points and reads
the shell about a stored vertex, so the same terms round in another
order.

The reference is the channel's stored boundary summed in exact rational
arithmetic (a one-off Python `Fraction` script over the bits of every
vertex point, plane origin and normal), once through the vertices alone
and once through each face's record at its anchor. Over all 70 built
runs of the row at ε 1e-9 both hold `w²` to `1e-8` of itself, so the
body is right and the whole error is the sum's:

| `Moved`, 10.5ε | pinned before 9529 | now | off the exact value now |
|---|---|---|---|
| `brick ∖ slab ∪ fill` | −6.50% | −2.79% | 0.028·2⁻⁵³ m³ |
| `slab ∖ fill`, `slab ∩ (brick ∖ fill)` | −7.46% | −1.89% | 0.019·2⁻⁵³ |
| `(brick ∖ fill) ∩ slab` | −8.56% | −2.02% | 0.020·2⁻⁵³ |

The largest of any run is 3.43% (`Moved`, 12ε) and `0.074·2⁻⁵³ m³`
(`Moved`, 21ε). So all four pinned runs are inside the 5% that every
other run is held to, and `MOVED_THIN_READS` is deleted: the row now
asserts the role, the corners and `w²` within 5% for every run, and pins
no last digits. The sum still states no bound of its own, which stays
with
`work/onedoor/a-needle-channels-f64-shell-volume-rounds-by-up-to-8-6-percent-at-eps-1e-9-since-pr-6505.md`.
