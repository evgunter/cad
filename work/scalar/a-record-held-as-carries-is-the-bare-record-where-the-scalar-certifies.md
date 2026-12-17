---
id: a-record-held-as-carries-is-the-bare-record-where-the-scalar-certifies
kind: issue
title: A record held as Carries is the bare record where the scalar certifies: concrete code makes one without carried, and Debug and size_of tell generic code whether it holds one
status: open
opened: 2026-12-03
priority: P2
parent: from-computed-claims-a-zero-tangent-at-a-dual
cost: M
---

From the two reviews of PR 8168 (the pcurve-door unit's first slice), as its fix list summarizes them; the reviewers' own reports are not on the PR. Read from the tree; nothing run for this row.

`Real::Carries<C>` (`crates/geom-core/src/real.rs`, the associated type on `Real`) is `C` itself at `f64`, `Interval`, the probe, and through them at `Sym<T>`; it is `Uncertified` at a dual. Its doc says a record is held only through `CertifiedEnclosure::carried` or the bridge (`Real::certified`). Where the scalar certifies that is not held by type:

- **Concrete code makes one without `carried`.** `<f64 as Real>::Carries<C>` is an alias for `C`, so any `C` in hand at a concrete certifying scalar is already a held record: `let held: <f64 as Real>::Carries<Cert> = cert;` compiles. The reviewers showed the same for `Real::Admits` on PR 8168, where it was fixed with a wrapper whose field is `geom-core`'s (`Admission`); `Carries` has the same shape and predates that PR.
- **Generic code can tell whether it holds one.** `Debug` on `T::Carries<C>` prints the record or `Uncertified`, and `size_of::<T::Carries<C>>()` differs between the two, so construction written at `T: Real` can branch on whether its scalar certifies without naming a certifying trait.

What is not at stake: a dual still cannot hold a record (`Uncertified` has one value and no payload), which is what DL5.3 rules. `Uncertified` at a dual is the ruled shape and is not this row's to change.

**What the fix would be.** The wrapper `Admits` now has: where the scalar certifies, `Carries<C>` is one `geom-core` type with a private field, built only by `carried` and by the bridge, opened only by `held`. That closes the first point. The second (`Debug`, `size_of`) is closed only if the wrapper's `Debug` says nothing a dual's does not and the two have one size, which a zero-sized `Uncertified` cannot give; decide whether that leak matters before paying for it. Every reader that today uses a held record as the bare `C` at a concrete certifying scalar has to go through `held`: count them first (`EdgeCurve`'s certificate is the one in production).
