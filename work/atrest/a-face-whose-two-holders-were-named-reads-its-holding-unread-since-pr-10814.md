---
id: a-face-whose-two-holders-were-named-reads-its-holding-unread-since-pr-10814
kind: issue
title: A finished face that two operand faces hold named both, and since PR 10814 names none
status: open
opened: 2026-12-25
priority: P1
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

**What a user meets**: the document fails. Driven through editor-core on main
at 534930f8b2 (`Node::Intersect` of the plate and the lump, the lump a union of
its frame and plug), each of the six refuses

    Naming(HoldingsUnread { face, refusal: Overlap { member_face, refusal: Unread(TouchUndecided) } })

and the same intersect with the lump written first names. The driver and the
six documents are in `probe/face-names` on `boxfinish/ring-probe-face-names`
(`python3 inset_docs.py`, then `cargo run < inset.docs`). No main from before
PR 10814 was driven through a document. What is known of it is the kernel's
holdings: both holders named before that merge, unread after it.

**Done when** the six documents name again, by both holders of that face, or why a straight-sided
face's holding is unread is said beside the refusal.

