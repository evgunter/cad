---
id: an-assertion-seat-handed-a-family-offers-no-each-member
kind: issue
title: An assertion seat handed a family refuses by kind and offers no 'each member'
status: open
opened: 2026-12-06
priority: P3
cost: M
design: true
refs: [a-family-picked-at-a-one-body-seat-offers-each-member]
---

Found by the sweep of `a-family-picked-at-a-one-body-seat-offers-each-member`.

DESIGN `[assertions]` "Families" says an assertion about each member of
a family "is written once, inside a binder over the family's keys". The
viewer's assertion tool cannot write that. Its body seat handed a family
refuses by kind: `DocSession::asserted` (`crates/viewer/src/session.rs`,
near `add_assertion`) gates the seat with `require_read(_, Body)`, so
`Refusal::WrongNodeKind` carries `each: None`
(`clearance_consumer::a_requirement_over_a_patterns_family_is_refused_by_kind`
pins the refusal). The split's target, the mirror's body and a
subtract's kept body now offer "Each member" (`SessionOp::EachMember`,
`crates/viewer/src/session/author.rs` `EachMember`). The assertion seat
is the one seat left that refuses a family with no offer.

**Owed:** an assertion seat handed a family offers "Each member" in the
same vocabulary: an `EachMember` arm for the assertion, written inside
the family's binder at its own indices. An assertion is no yield, so
this has to say how the binder holds it. It also has to say what the
other seat reads (one body, or the same family in lockstep). Both need a
designer before a lane builds it.


