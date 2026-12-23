---
id: truncating-an-f64-to-k-significant-bits-is-written-twice
kind: issue
title: Cutting an f64 toward zero to its leading k significant bits is written twice, in quad's yield rank and mesh's developed cone
status: open
opened: 2026-12-15
priority: P4
cost: E
---


Found in the review of PR 9329. `work.py territory` puts the two sites in quad's and in tesslane's and tesslie's ground, so it is filed here.

## What

One operation, two spellings, both masking the low fraction bits of an `f64`'s bit pattern:

- `crates/geom-brep/src/props/quad/run.rs` `yield_rank` (~631): `f64::from_bits(y.to_bits() & !((1u64 << (52 - YIELD_BITS)) - 1))`. With `YIELD_BITS = 3` it keeps three fraction bits, the leading 4 significant bits.
- `crates/mesh/src/trimmed.rs` `significant` (~2419): `f64::from_bits(x.to_bits() & !((1u64 << (53 - bits)) - 1))` keeps the leading `bits` significant bits.

Both cut toward zero on a normal value. On a subnormal the mask counts from the bit pattern's top, not from the value's leading one, so "k significant bits" holds only for normals in both. `yield_rank` reads positive finite yields; `significant` reads sines, cosines and scaled lengths.

## What closing it takes

One `significant(x, bits)` beside `geom_core::exact`'s decode, its subnormal behaviour stated (by the value's leading one, or the bit pattern's top, said which). Both sites read it, and `yield_rank` asks for `YIELD_BITS + 1` bits. If the subnormal behaviour changes for either reader, read what moves.
