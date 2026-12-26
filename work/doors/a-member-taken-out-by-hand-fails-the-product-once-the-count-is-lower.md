---
id: a-member-taken-out-by-hand-fails-the-product-once-the-count-is-lower
kind: issue
title: A member taken out of the product by hand, then a lower count, fails the product
status: open
opened: 2026-12-25
priority: P2
cost: M
---

Found by the review of PR 11027 (probe `a2`, `mod review_10573` in `crates/viewer/tests/lists_keep_their_entries.rs` on `doors/one-member-of-a-listed-family-review`).

Take member 2 of three out of the product, and set the count to 2. The product fails: "the body the slot reads: … failed", since its entry `…xs less xs[2]` leaves out a member that the family no longer has. That is the ruled reading of a key out of range (`NodeErrorKind::MemberLeftOut`), and it is loud. But no feature is broken here: the person removed a box that would no longer exist.

- An entry that *lists* the gone member (`xs[2]` at a count of 2) fails the product too. That one can be taken out by **Take out of the product** on the pattern, and an add drops it (`a_member_past_the_count_can_be_taken_out`). What is left here is the entry that leaves the member out.
- With member 2 alone left out, **Add to the product** on the pattern is refused as in the product already.
- An add of any other member that is out drops the stale key (`lists::with_member`), and mends the product.

**Likely cure.** The failure offers an act that drops the key, as other failures offer theirs (`crates/viewer/src/recourse.rs`), judged as they are by what it leaves.

**Done when** the failed product offers a press that mends it, and a row lowers the count and presses it.
