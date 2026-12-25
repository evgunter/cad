---
id: a-split-of-each-member-is-not-drawn
kind: issue
title: A split of each member of a family is drawn nowhere in the viewport, though its halves are bodies
status: closed
opened: 2026-12-24
closed: 2026-12-25
priority: P1
cost: M
---

Found by the review of PR 10530 in the app. A family `P` is split member by member (`SessionOp::EachMember`). Its halves evaluate and have the right volume, and the viewport says "Split is not drawn: … evaluated once per member". Main does the same. There the uncut family stays in the product, so something is still in view.

**Settled.** A body of a family of splits is addressed `2·member + port`: the members in order, each its two halves in turn. The kernel holds that order in one place (`SplitHalf::member_body` and `of_member_body`, `crates/editor-core/src/names/role.rs`), and `FamilyResult::read_at` turns an index into a port and a place. The picks, the picture, the marks, the clearances and `Doc::read_of_body` ask it, and so does `viewer::world::half_body`.

- Each half is drawn, and is picked by its own index and in its own names (`picture_draws_bodies::a_split_of_each_member_is_drawn_and_picked_half_by_half`, through the viewport's index and its rays; `binder_split_halves::a_family_of_splits_draws_and_picks_each_half`).
- The split takes each member's place in every list, as a cut does (`lists_keep_their_entries::each_member_cut_takes_the_familys_place`).
- The two readers that the review named, `world::copy_source` and `nodes::spelled_body`, read a half by its member.
- Two more read one so now: a group no longer lists a half that a feature took (`product_group::halves_of_a_family_with_one_taken_join_as_what_is_drawn`), and a picked half's face resolves in the panel, which the app showed and no row did.
- A boolean seat reads a half picked on one member as that member's, `split.above[i]`, where nothing shows the split whole, as it does any family's member (`combine_ops::a_pick_on_a_members_half_reads_that_half_of_that_member`).

**Left**: a fillet, a chamfer or a shell of a picked half is refused, as it is for a split of one body (`a-blend-or-a-shell-of-one-half-of-a-split-is-refused`).
