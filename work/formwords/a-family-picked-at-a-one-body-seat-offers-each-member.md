---
id: a-family-picked-at-a-one-body-seat-offers-each-member
kind: issue
title: A family picked at a one-body seat offers 'each member', which writes a binder; today the seat only refuses
status: dispatched
opened: 2026-12-01
priority: P2
cost: M
refs: [a-family-read-at-a-body-seat-maps-implicitly]
branch: formwords/each-member-at-a-one-body-seat
---


Residue of `a-family-read-at-a-body-seat-maps-implicitly` (the binders
program), whose design says: "A family picked in the tree at a one-body
seat offers 'each member', which writes a binder the tree shows."

**Today** the viewer's one-body seat only refuses a family. The body
gate `holds_body` (`crates/viewer/src/session/refuse.rs:128`) does not
admit a family a binder yields, because it applies the edit door's slot
check. So `admits_read` (`crates/viewer/src/session/refuse.rs:104`)
answers false, and `required_read` (`crates/viewer/src/session.rs:6206`)
refuses with `Refusal::WrongNodeKind { wanted: Body }`. Nothing is
offered. The kernel refuses the same read by kind at its door and on
load (`review_binders_a::every_one_body_seat_refuses_a_family_at_the_door`,
`::every_one_body_seat_refuses_a_family_at_load`), with the recourse
`{k in xs: op(xs[k])}`, which the viewer never writes.

**Owed:** at a one-body seat, a family pick offers "each member". The
offer writes a binder over the family's keys around the operation,
`{k in xs: op(xs[k])}`, yielding its result, and the tree shows that
binder. The pattern tool already writes a binder around one placement
(`crates/viewer/src/session.rs:4220`), so the session has the writer. A
row picks a pattern at a mirror's body seat, takes the offer, and
reads one mirror per member.
