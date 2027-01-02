---
id: a-face-whose-two-holders-were-named-reads-its-holding-unread-since-pr-10814
kind: issue
title: A finished face that two operand faces hold named both, and since PR 10814 names none
status: closed
opened: 2026-12-25
priority: P1
cost: M
closed: 2026-12-29
branch: atrest/two-holders-named-again
pr: 12240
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

**Done when** the six documents name again, by both holders of that face, or
why a straight-sided face's holding is unread is said beside the refusal.

## Closed

**Main names them again since PR 11811** (4338c00bd5, 2026-12-27, a day after
this was filed), which cured
`a-line-that-two-turned-faces-share-is-left-open-between-its-two-copies`. This
is the same case.

**The cause.** The finished face's edges are the plug's own, and lie on the
sides of the plug's top a rounding apart in direction. The boundary pass reads
each two as one run, with nothing left open. PR 10814 then had
`touch_arc::reads` ask the two edges' carriers whether they touch near a piece's
middle, wherever no touch on the pass's list held it. Followed out to where they
stand clear of each other (1e8 m away or more, as PR 11811 has it), two such
lines escalate: `TouchUndecided`, about a place that neither edge
reaches. The run now answers, and the corners at the point are read.

**The least body** is a plate met with a triangular plug flush with its top, the
plate written first. No turn, frame or union is needed: only that no side of the
plug is along an axis. Which outlines refused followed the rounding. Of 60 drawn
plugs of three to five sides, 30 did on the tree before PR 11811, and on the same
tree `inset/44` and `/55` no longer did while 22 seeds of the first 100 did.

**Compared**, over `inset` 0 to 99 (1,887 operations), every face by its corners
and its holders:

- The tree before PR 11811 has 54 unread faces in 44 operations, all
  `TouchUndecided`. On main each is held by two, and the other 23,781 are held as
  they were. No refusal is left.
- Of the 1,185 bodies that the tree before PR 10814 builds, main builds each with
  the same cells, volume and holders, 20,985 faces of 20,985. 126 operations that
  refused there build on main, by other changes.
- The six documents name on both, each face by the same holders.

**Rows.** `shared_run_rows::a_flush_plugs_top_is_held_by_both_tops`, the least
body, and in the fast set, which had no row of this. Its neighbour
`an_outline_a_few_eps_inside_another_is_unread`, which still refuses (it reads shared area since PR 11988, and the
row is `an_outline_a_few_eps_inside_another_shares_its_area`).
`a_plug_flush_with_a_plate_is_named_for_both` in editor-core, the document
`inset/32` in both orders of the lump and of the intersection.
