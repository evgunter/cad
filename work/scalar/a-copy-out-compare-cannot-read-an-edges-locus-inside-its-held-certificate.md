---
id: a-copy-out-compare-cannot-read-an-edges-locus-inside-its-held-certificate
kind: issue
title: The copy-out compare cannot read an edge's locus once it is inside the held certificate
status: open
opened: 2026-12-13
priority: P2
parent: the-edge-door-folds-into-the-certify-bridge
cost: E
---



Filed by the edge-door unit (`the-edge-door-folds-into-the-certify-bridge`,
branch `scalar/edge-door-folds-into-the-bridge`), which moved check 6's
`LocusCertificate` from a bare `EdgeCurve::locus` field into
`geom_brep::Certificate<T>`, the record the scalar holds
(`T::Carries<Certificate<T>>`).

`EdgeCurve::stored_differences` (`crates/geom-brep/src/certify.rs`,
test-support; read by `topo::copy_out::stored_differences` and the
copy-out rows in `crates/sweep/tests/a_dual_body_copies_out_to_its_plain_build.rs`)
is generic over two scalars `T`, `U`, so a held record is opaque to it:
it compares the certificate by `Debug` only. `Certificate`'s `Debug`
prints `samples` and `max_residual` and leaves the locus out, because
`fixture::digest` (`crates/editor-core/tests/fixture/digest.rs`) reads
geometry through `Debug` and every digest pin would move on a
respelling (`work/green/a-fixture-digest-pin-moves-on-a-debug-respelling.md`).
So the compare's former `locus` arm (`LocusCertificate::stored_numbers_equal`)
went with the field: a copy-out whose rebuilt locus support differs
from the plain build's now passes the compare.

The removed arm was the only test read of a locus's equality. The
compare sites that now pass a copy whose locus is absent or differs
(counted at the edge-door fix head):

- `crates/sweep/tests/a_dual_body_copies_out_to_its_plain_build.rs` (2)
- `crates/sweep/tests/review_copy_out_1.rs` (5)
- `crates/sweep/tests/review_copy_out_differential.rs` (3)
- `crates/editor-core/tests/a_dual_corpus_copies_out_to_its_plain_build.rs` (2)
- `crates/editor-core/tests/a_dual_stores_a_searched_crossing_as_its_record_does.rs` (1)
- `crates/topo/src/copy_out.rs`'s own row (~597)
- `crates/topo/src/validate.rs`'s helper (~12369), through
  `topo::copy_out::stored_differences`

**The merge with PR 9108** (BOXFINISH, `boxfinish/bare-fields`, open)
has to pick the reader. 9108 keeps the locus as a separate
`Option<HeldLocus<T>>` and compares it by the held value's `Debug`
(which prints the locus support whole). The edge-door unit holds the
locus inside `Certificate<T>`, whose `Debug` leaves it out. Taking the
edge-door shape and 9108's `Debug` compare together compares nothing of
the locus. Whoever merges second either gives the locus a reader here
(one of the options below) or states that this row stands open.

Options: a `Debug` form for the locus that `fixture::digest` skips; a
test-support reader of a held record at a certifying scalar
(`CertifiedEnclosure::held`) that the compare calls where both scalars
certify; or digesting values rather than `Debug` text (the green row's
own fix). Nothing run beyond the unit's local builds.
