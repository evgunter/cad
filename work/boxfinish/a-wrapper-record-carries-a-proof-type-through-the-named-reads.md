---
id: a-wrapper-record-carries-a-proof-type-through-the-named-reads
kind: issue
title: A record outside geom-brep that wraps a proof type and opts in to Reads carries the proof to another scalar by read_brackets: the read asks nothing of a record's fields
status: open
opened: 2026-12-20
priority: P3
cost: M
---


Found by PR 9104's delta review (the two-doors unit, at `c3927d9bbd`). It is demonstrated by `crates/geom-brep/tests/review_two_doors_1.rs`'s `probe_a_wrapper_carries_a_proof_type_through_the_bracket_read`, which compiles at that head.

`geom_core::scalar_map::Reads` is opt-in per record. No proof type opts in: `Proposal`, `Along`, `Bisected`, `Located`, and the composite walk's `Bracket`. The orphan rule (E0117) stops an outside crate writing `impl Reads` on a proof type itself.

But the trait asks nothing of a record's fields. The proof types keep the map the projection needs (`MapScalar`). So a record outside `geom-brep` can:
- derive `MapScalar` over a `Bisected`, a `Located`, an `Along` or a `Proposal`;
- write `impl Reads<T> for Wrapper<T> {}`;
- get each proof at `Interval` from `read_brackets()`, or at `f64` from a shadow read.

That is a proof "made only by a walk" made by a read instead: a certificate a downstream crate can forge. Today no record in the tree does this. What keeps a wrapper out is only that none exists (`Reads`' doc says so).

**What would close it.** A read that asks each field for the read: the derive emits a `Reads` bound per field (as it emits `MapScalar` per field), or `Reads` is a derive of its own whose fields must each be `Reads` or `HoldsNoScalar`. Then a wrapper of a proof type does not compile, and the probe row becomes a `compile_fail` pin.
