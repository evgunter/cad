---
id: an-assembles-contact-carry-raises-emission-for-a-bridge-the-graft-keeps-total
kind: issue
title: A graft's contact carry raises NamingError::Emission for a missing image, though the graft's bridge is total over the member it grafted
status: open
opened: 2026-11-01
priority: P3
cost: M
---

A graft that carries a member's contact records maps `topo`'s refusal to
`NamingError::Emission { what }` (`crates/editor-core/src/eval/framed.rs`, the
`GraftIn::Carry` arm, `Self::lost(&refusal)`). `what` is "vertex", "edge" or
"face" where the bridge has no image for a record's cell, and "cell pair" for
the other `topo::CarryRefusal` arms. As an `Emission` it renders as "...: face",
which reads as no sentence. (The raise used to sit in `wire_assemble` and
`distribute`; it lives once now.)

**The image arms** have the argument that `name_assemble` states as
`GRAFT_TOTAL` (`names/emit.rs`): `topo::graft_disjoint_all_keyed`'s bridge is
total over the source's live entities, a rigid move keeps keys, and a member's
records cite live cells of its own body. So those arms look like row-4
`unreachable!` with that why.

**The "cell pair" arms are not argued here.** They need their own D9 argument,
arm by arm. The product gather's use of the same carry refuses
`ProductError::ContactLineage`; that door is outside this row.
