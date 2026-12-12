---
id: check-7-at-a-dual-hands-on-its-own-round-zero-beside-roles-read-at-the-base
kind: issue
title: Check 7 at a dual hands on its own round-0 parts as the body certificate, beside roles read at the base
status: open
opened: 2026-12-12
---


Found by `the-piece-sort-reads-shell-roles-at-a-dual-on-the-value-channel` (`boxfinish/piece-sort`), which puts a dual's role reads at the base in `role_walk_set`'s dual arm (`AtRestPolicy::role_walk_at_base`, `topo::props`).

The structural tier-3 doors (`validate_geometric_structural`, `validate_geometric_certificate_structural` and the pseudomanifold pair, `validate.rs`) take any `T: Decide + Bounds + AtRestPolicy`, `Dual64` included. There check 7 (`plus_v_by_sign`) builds each solid's `SignCertificate` at round 0 at the dual and hands the set to `role_walk_set`, whose dual arm reads the roles on the body copied out. It then:

- hands the dual's own round-0 parts on as the body certificate (`SignCertificate::assembled`), beside roles that were read at the base;
- for a sign left unresolved, reads `bracket(part)`, the dual's own round-0 bracket, into `VolumeSignUnresolved`, beside the base's refusal.

There the two read as one finding. `role_walk`'s doc says so. No production door runs tier 3 at a dual today (a dual's finish is tier 2), and the switch (`a-replay-finish-admits-a-body-the-builds-own-finish-refuses`, unit 5) runs the base's own finish on the copy. The fix shape: either the dual arm hands back the base's round-0 brackets with its roles, or the certificate-returning structural doors refuse a dual by type. That choice is the switch's to make.
