---
id: a-same-kind-pairs-canonical-order-reads-arena-keys
kind: issue
title: A same-kind pair's canonical order reads arena keys
status: open
priority: P3
opened: 2026-11-21
cost: M
---

A `LocusCertificate` compares its surface pair in order, because the
limbs decide operand by operand and a read replays those decisions in
order (`crates/geom-brep/src/locus_certificate.rs`, `reads`). Check 6
puts the pair in one order before it asks the limbs: by `SurfaceKind`,
and, between two surfaces of one kind, in the order the edge's
`SurfacePair` names them (`crates/geom-brep/src/certify.rs`, the
`let locus = match &resolved` arm).

That fallback is arena-key order. A door that names a plane∩plane or
cylinder∩cylinder edge's pair the other way, such as a partner
operand's copy, misses the kept certificate and derives again. It costs
time only: a miss is a derivation, never a wrong read.

The fix is an order on surface content for two surfaces of one kind,
read at check 6 in place of the named order. No such order exists in
geom today (`Surface::shares_content_by` is equality only), so this is not
a two-line change. Found in the confirmation review of PR 7193.

## 2026-12-23: a certificate covers its pair in either order

`LocusCertificate::covers` reads the pair in either order, and a read
replays the record of the proof it rests on, so a copy that names a
same-kind pair the other way reads. What is left is a derivation's own
record: two doors that each prove one edge, naming the pair apart, record
the two operands' decisions in two orders.
