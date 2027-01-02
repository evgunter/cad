---
id: a-question-that-witness-and-leaf-both-leave-unanswered-is-certified-over
kind: issue
title: A question that witness and leaf both record as unanswered is no difference, so the leaf can certify over it
status: closed
opened: 2026-12-26
priority: P1
cost: M
closed: 2026-12-26
---

**By reading (main f53f2eb43b). No document is known.** A question of the
reader door that ends on no margin leaves no escalation. Three callers put
`k_stats::unanswered` on the record instead: `k_stats::ask`,
`says_refused` in `crates/geom-brep/src/curve_pair.rs`, and
`crates/geom/src/curves/on_carrier.rs`. It is an ordinary verdict
(`DoorRead::Unanswered`, `Zero`), so where the witness and the leaf both hold it
their records agree, and where the caller goes on, the leaf certifies. A walk's
spent budget ends so (`MeetFault::Unsettled`), and another member may settle it.
A caller of `read_in_turn_with` that gets `Unanswered::Unrecorded` leaves nothing
at all.

It is `a-candidate-that-witness-and-leaf-both-leave-unread-is-certified-over` in
another channel. `census::one_carrier::stopped_on_a_limit` gives the reason and
records an escalation with no margin instead.

**Counted**: no certified leaf of editor-core's fast set (140) or of the cut
sketches at 1e-3 (25) has a witness that holds one, and none of the 35 corpus
documents does at `f64`. The slow set was not counted.

**Done when** no leaf certifies over one, with a row that drives it or plants it.
