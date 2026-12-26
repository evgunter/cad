---
id: rational-carrier-bound-differences-loose-vecs-beside-two-vectors
kind: issue
title: rational_carrier_m_bound differences owned Vecs beside kv and kv1 through difference_coeffs
status: closed
opened: 2026-10-10
closed: 2026-12-24
---


Found by the `coefficient-vector-pairing-survivors` sweep (NURBS).

`crates/mesh/src/chords.rs` `rational_carrier_m_bound` builds `w_pts`
and each homogeneous channel as owned `Vec`s, differences them with
`kv.difference_coeffs`, and differences again against a `kv1` it
materialises by hand — two levels of the derivative ladder travelling
as loose `Vec`s beside two vectors, each re-minted by count.

Disposition: build each channel with `KnotVector::with_coeffs_from_fn`
and take the second level from `SplineCoeffs::derivative` (an owned
`SplineCoeffsBuf` beside `KnotVector::derivative`), as
`props::quad`'s `DerivLadder` now does.

## Closed (2026-12-24, tracker clean-up): fixed

`rational_carrier_m_bound` (`crates/mesh/src/chords.rs`) reads its bound from the curve itself, `Included::included::<Interval>(n).accel_upper_bound()`. No loose vectors or second knot vector are left there.

- 2026-12-26 — moved from CHORD to TESSLANE by `git mv` when the kernel/mesh tracks merged (`docs/doc-ledger/chord-and-tesslie-merge-into-tesslane.md`), id and body unchanged.
