---
id: a-face-whose-two-holders-were-named-reads-its-holding-unread-since-pr-10814
kind: issue
title: A finished face that two operand faces hold named both, and since PR 10814 names none
status: open
opened: 2026-12-25
priority: P2
cost: M
---

**Found** (BOXFINISH) comparing two heads over the frames and plugs of the
review of PR 11167 (`fate_hunt.rs`, family `inset`, on `review/fate-cut`):
`plate ∩ lump` of `inset/32`, `/44` and `/55`, each in two orders of the
lump, six operations of 1,136. `f64`, default ε.

The bodies are the same cells, counts and volume. One face of each, the
plug's top where the plate's top runs through it, was held by two operand
faces, and `BooleanBody::holdings` named both. Now it is

    Refused(Overlap { member_face, refusal: Unread(TouchUndecided) })

**Bisected to one merge** with `inset/32`: 401da323c3, the merge of PR 10814,
refuses so, and its first parent does not. Main at fd87bd8bc9 does. That PR
says that some corners go from an answer to a refusal, and names two arcs a few
ε deep in each other as what is left. This face has straight sides only.

**What a user meets**: nothing in the body. A name or a contact that rests on
which operand faces hold that face has nothing to rest on.

**Done when** the six name their two holders again, or why a straight-sided
face's holding is unread is said beside the refusal.

