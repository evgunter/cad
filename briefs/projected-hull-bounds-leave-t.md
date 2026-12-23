# Unit: the projected incidence computes with bounds as if they were values

Row: `work/scalar/projected-hull-bounds-are-operands-of-t-arithmetic.md` (P2, M), a child of the P1 `from-computed-claims-a-zero-tangent-at-a-dual`. Common brief: `briefs/implementer-common.md`. Branch `scalar/projected-hull-bounds-leave-t` from `origin/main` as you find it.

**What is wrong.** `crates/geom-brep/src/pcurve_cache/projected.rs` takes a hull's bound, an `f64`, turns it into a `T` through `T::from_computed`, and computes with it. DL5.2 (`crates/geom-core/README.md`) says that a bound decides at `f64`, or rides on a margin as its allowance, and never becomes a `T`. A dual reads such a value as one that does not move with the inputs. The gate counts 13 of these: `grep -rn "owed(projected-hull-bounds" crates`.

**The row's route:** this arithmetic is certification over brackets, so run it at `Interval` and hand back `f64` bounds, which the callers decide through the `Margin` doors. Check that route against the tree before you build on it: rows have landed since that closed these interiors to a dual and made reads answer a refusal.

## Done when

- no site is marked owed to this row, and the row says what each became;
- every certificate that this file produces today is still produced, and no verdict moves that is not explained. A floor that gets wider at `Interval` is a finding with its number, not a pad;
- the bound is not read twice, once as a bracket and once as a value.

**Stop and report** if a site's bound has to be summed into a margin that is formed at `T`: that is the lever door's question (`lever-arms-read-as-f64-bounds-still-enter-lever-t`), which is not yours.

**Coupled ground.** PCERT's PR 9966 changes `spline_incidence.rs`, beside this file. `Net::floor` there no longer lifts anything (the row's 2026-12-11 section).

Review: letter M, single, full. A certificate's floor is silent when it is wrong.
