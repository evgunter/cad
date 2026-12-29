---
id: a-group-that-comes-in-brings-both-shells-of-one-box
kind: issue
title: A group that comes in brings both shells of one box, as the control advises
status: closed
opened: 2026-12-29
closed: 2026-12-29
priority: P1
cost: M
---

Found by the last look at PR 11262 (`review/pr-11262/report-3.md` on `doors/one-member-of-a-listed-family-review`, `t_gn3`). The add does this on main, and its button names both shells.

A placed group that is not in the product lists boxes 0 and 2 one by one, or 0 alone. There is a shell of each box, and a second shell of box 0. The add of the pattern is held: "each member of the pattern is used by Shell, which the product does not have: add that instead". That add brings the group in as what its members have become, and box 0 has become two shells: 2.464 boxes, where a shell of each is 1.848.

Which of the two shells the group is to have is not said by the list. An add of one of them says it (`group::Asked`).

**Done when** the add of a shell of each brings no second shell of box 0, or the control does not advise it, and a row follows the advice to its end.

## A second fault, of the same choice

Found while this was planned. With the pattern listed whole, a press on the second shell of box 0 dropped boxes 1 and 2 without a word: 3.000 boxes to 0.616 with the group in the product, and 0.616 where it came in. The version was chosen for the whole family, and not for each member.

**Cured, both**: the version is chosen for each member that a list has. It is the one that the press names; else the only one; else the press is held, and names the two. `rows_in_lists::of_two_shells_of_one_box_the_one_that_is_pressed_comes`, `a_version_takes_the_place_of_the_other_and_of_no_more`, `two_versions_of_a_listed_box_are_named`.
