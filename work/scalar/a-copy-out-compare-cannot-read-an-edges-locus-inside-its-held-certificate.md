---
id: a-copy-out-compare-cannot-read-an-edges-locus-inside-its-held-certificate
kind: issue
title: The copy-out compare cannot read an edge's locus once it is inside the held certificate
status: open
opened: 2026-12-13
priority: P3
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

Options: a `Debug` form for the locus that `fixture::digest` skips; a
test-support reader of a held record at a certifying scalar
(`CertifiedEnclosure::held`) that the compare calls where both scalars
certify; or digesting values rather than `Debug` text (the green row's
own fix). Nothing run beyond the unit's local builds.
