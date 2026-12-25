---
id: a-split-of-each-member-is-not-drawn
kind: issue
title: A split of each member of a family is drawn nowhere in the viewport, though its halves are bodies
status: dispatched
opened: 2026-12-24
priority: P1
cost: M
---

Found by the review of PR 10530 in the app. A family `P` is split member by member (`SessionOp::EachMember`). Its halves evaluate and have the right volume, and the viewport says "Split is not drawn: … evaluated once per member". Main does the same. There the uncut family stays in the product, so something is still in view.

**Cause.** A drawn body is addressed as a node and one body index. The kernel's `names::interrogate::family_output_body` answers a family of bodies by member, and refuses a family of splits: "a split's two halves are two ports, which one `(node, index)` address does not tell apart". The picks, the marks and the tessellation all use that address.

**What is there to build on.** `viewer::world` numbers such a body `2·member + port` (`world::half_body`), and `Covers`, `body_count`, `seat_read` and `seat_member` read it so. The kernel needs the same order in `family_output_body`, in the names' `EntityRef::body`, and wherever a body index is turned back into a member.

**Held back until then:** a split of each member takes no list entry over (`DocSession::each_member`, `crates/viewer/src/session.rs`), so that it does not take what is drawn out of the picture.

**Closes when** the halves are drawn and picked, with a row that reads the viewport and not `Picture`, and the split takes each member's place as a cut does.

**Two more readers of the body index**, for whoever draws it (the review of PR 10530):

- `world::copy_source` answers a member's place in its family as `Source::body`, which `crates/viewer/src/marks.rs` then reads as `2·member + port`.
- `nodes::spelled_body` names a half for bodies 0 and 1 alone. `world::half_at` is the inverse to ask.
