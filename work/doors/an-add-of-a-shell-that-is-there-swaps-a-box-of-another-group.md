---
id: an-add-of-a-shell-that-is-there-swaps-a-box-of-another-group
kind: issue
title: An add of a shell that is there swaps a box of another group, and a copy is added over the box it stands on
status: closed
opened: 2026-12-26
closed: 2026-12-29
priority: P2
cost: M
---

Found by the last look at PR 11262 (`review/pr-11262/report-3.md` on `doors/one-member-of-a-listed-family-review`, row 5; probe `s_apart`). Main does the same in both.

1. A pattern of three in its own space, and a shell of each. Add shell 1, then box 0: two groups. Add shell 1 again, which is there. The press swaps box 0 for shell 0 (1.616 boxes to 1.232).
2. A pattern of the pattern is made. With box 0 in, an add of the copy [0, 0] puts it on box 0, where it stands (2.000 to 3.000), and the button does not say so.

`Shows::stands` (`crates/viewer/src/group.rs`) answers whether a copy stands on a body that the product shows; the door does not ask it of a member of a pattern that is asked for by itself.

**Done when** the first press is held, the second is held or says what it stands on, and a row does both.

**Cured**: both are held. The door asks `Shows::stands` of a member too, and one made body that is there moves nothing (`rows_in_lists::one_made_body_that_is_there_is_held`, `an_add_of_one_made_body_is_of_its_own_member`).
