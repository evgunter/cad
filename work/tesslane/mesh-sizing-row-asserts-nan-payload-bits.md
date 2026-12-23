---
id: mesh-sizing-row-asserts-nan-payload-bits
kind: issue
title: sizing's bitwise row asserts the bits of NaN + NaN, which Rust leaves unspecified: red in an incremental opt-level-1 build with --features budget
status: open
opened: 2026-12-02
priority: P3
cost: E
---


Found while timing PR 8040, on one 4-core box running `cargo test -p mesh --features budget` with the mesh budget job's profile env (opt-level 1, line tables, incremental build). `mesh::sizing::tests::each_operation_is_bitwise_the_bare_spelling_it_replaced` (`crates/mesh/src/sizing.rs`, about line 1153) fails twice in a row:

```
pad at band NaN, x NaN (bitwise, NaN included)
  left: 9221120237041090560   (0x7FF8000000000000)
 right: 9223372036854775807   (0x7FFFFFFFFFFFFFFF)
```

`x` is the band's lower neighbour, `f64::from_bits(NAN.to_bits() - 1)`, a signalling NaN. `Eps::pad(x)` is `bound + self.0`, and the row compares its bits with an inline `x + band`. Rust leaves the payload and sign of a NaN that arithmetic returns unspecified, so the two spellings may differ by inlining or constant folding alone. The hosted rows pass it: the nightly's `dev-budget` lib run of 2026-12-02 read 254 passed. So it is a row that can go red by build configuration rather than by a change in `pad`.

**Also red without `--features budget`** (2026-12-23, found on PR 9966's branch,
then on main by its review): on main `8c0bd89012`, built with the PR gate's profile variables
(opt-level 1, LTO `off`, line tables only, stripped), it fails with the same
bits. It passes there with the LTO variable unset, full debuginfo and
`--features budget`. So a local run at the gate's profile meets it.

**Done when** the row compares NaN results as NaN (both NaN, or the same bits when neither is) and keeps comparing every other result bit for bit.
