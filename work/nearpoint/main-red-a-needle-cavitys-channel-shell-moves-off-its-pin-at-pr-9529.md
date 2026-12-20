---
id: main-red-a-needle-cavitys-channel-shell-moves-off-its-pin-at-pr-9529
kind: issue
title: Main red (slow set, default ε): a_needle_cavity_builds_at_every_definite_width reads its channel's shell off its pin since PR 9529
status: open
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
