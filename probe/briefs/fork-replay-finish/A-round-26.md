Signed as it stands, every sentence. Your For Ev question too: no change from me.

**The four differences: I sign the merged text's choice on each.**
1. **Reach.** The base side's `store` returns it for every door that states one. Looked: `geom-brep/src/curve_face/store.rs`, the `admits!` macro (the `StoresCrossing` impls for `f64`, `Interval`, `Probe`) calls `NurbsLane::<Self>::admit_stored`, which returns `(Self, Bounded<Self>)`. `Proposed::stored` (same file) carries that `bounded` into `Stored`. A door that states no reach returns `Bounded::Unstated` from either side, and the merged sentence covers both cases ("the reach the base scalar's side stated when it admitted the value").
2. **Both DL5.2 sentences change.** Agreed.
3. **"A dual meets no certifying bound" is true of the built state.** `Dual<B>` fails `Certifies` and `CertifiedEnclosure` by their `Value = Self` bounds (`real.rs`, the two trait items; `dual.rs`, `type Value = T`). The new `impl StoresCrossing for Dual<B>` adds a bound on `B` only (`B: StoresCrossing`). The `Certifies` bound stays inside `B`'s own `admit_stored`, so it is never on the dual. The old "nothing a dual instantiates is bounded on a certifying trait" would be false of that impl, so dropping it is right.
4. **ERROR-DESIGN entry.** The shorter wording, signed.

**The three source checks: all unchanged.**
- **geom-core README DL5.3** ("`Real::certified` … at a dual it runs nothing and holds `Uncertified`"; "A door whose dual side builds something … is a per-scalar trait with a body on each side"): both stay true.
  - The impl is untouched (`dual.rs`, `fn certified`). Its one caller is `row_at_rest` in a finish (your check). Under the state a dual's finish runs its base's finish on the copy, so that caller is never reached at a dual.
  - The stored crossing stays a per-scalar trait with a body on each side; the dual's body now calls the base's body.
- **`Real::Admits`** (README lines 298–306, "A proposal (DL5.2) has no derivative the model determines …"): nothing becomes false.
  - The dual's `Admits` is still a type with no values. The dual side never holds an admitted proposal: it receives the base side's admitted base value and returns a lifted `T`, a solved value with its tangent.
  - "a dual's arm being unreachable" stays true.
  - "owed to a dual with the tangent of the equation it solves; where that construction is not built, the dual build refuses" is exactly the merged DL5.2 sentence.
- **ERROR-DESIGN E1 (b)** ("**seed vectors** for dual passes"): nothing false.
  - The analysis lane still projects each parameter's distribution to a seed. A dual build that seeds K slots is still a pass. Read at `docs/ERROR-DESIGN.md`, "E1 — Distributions are document-layer parameter metadata".
  - I found nothing else in E1 the state touches.
