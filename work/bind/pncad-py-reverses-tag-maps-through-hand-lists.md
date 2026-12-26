---
id: pncad-py-reverses-tag-maps-through-hand-lists
kind: issue
title: pncad-py reverses tag maps through hand-written lists: Formula.zero's four dimensions, role_of beside role_word, target_axis beside axis_word
status: open
opened: 2026-12-05
priority: P4
cost: E
---


Found in review of PR 8479 (the façade audit). These inward word maps are written by hand
beside the forward map they invert:

- **`py/expr.rs` `Formula.zero`**: finds the `Dimension` whose `errors::dimension_tag` is the
  word by scanning a hand list `[Length, Angle, Scalar, Count]`. A fifth dimension would be
  unreachable here and nothing would go red. The refusal prose lists the four words a second time.
- **`py/pose.rs` `role_of`**: a hand `match` from word to `PoseRole`, beside `role_word`'s hand
  `match` the other way. The two agree only by construction.
- **`py/mate.rs` `target_axis`**: a hand `match`, beside `axis_word`.

Two inversions already have the right shape and are what to copy:
- `py/mate.rs` `signed_axis` walks the kernel's own `SignedAxis::ALL` and compares `name()`.
- `slot_word.rs` inverts the slot alphabet against its committed inventory.

What fixing it is: invert each map over the kernel's own enumeration (`ALL`, or an exhaustive
`strum`-like list the kernel owns), or pin the pair in `TAG_INVENTORY` the way `slot_word` is
pinned.

The sweep was a grep for `.find(|…| …_tag(…) ==` / `.name() ==` / `role_word(…) ==` in `src/py`
and `src`, then a read of `tags.rs` and `errors.rs` for inward maps. Grep cannot see an inverse
spelled as a free `match` with no forward call beside it. That is how `role_of` and
`target_axis` were found, by reading.

- 2026-12-24, tracker clean-up: P4, from P3: it improves the code or its own guards, and no caller meets it.
