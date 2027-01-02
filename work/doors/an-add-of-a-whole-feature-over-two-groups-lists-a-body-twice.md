---
id: an-add-of-a-whole-feature-over-two-groups-lists-a-body-twice
kind: issue
title: An add of a whole feature puts a body in twice where two groups of the product show its members
status: open
opened: 2026-12-29
priority: P1
cost: M
---

Found by the review of PR 12199 (m3), and measured on its head after the cure of the rest. Main does it on the add of one shell too.

Three boxes of a pattern, with a shell of each. The product has two groups: one lists boxes 0 and 1, the other box 2 and shell 0. An add of all of the shells ("Place Shell but Shell[2] into the world and replace the pattern of Extrude with Shell but Shell[2] in the product") leaves box 2, shell 1 and **shell 0 twice**, once in each group.

**Cause, read.** An add of a whole feature is swept through one group's list: `AsNow::read` (`crates/viewer/src/group.rs`) puts what each entry has become in its place, and asks only what that same list has met already (`AsNow::meets`), not what the other groups show. `Way::of` (`crates/viewer/src/session/product.rs`) asks `takes_a_place` of the one list too, where the whole feature is asked for.

An add of **one** body does not do this: it is asked of every list of the product (`AsNow::read_as_shown`, `Shows::stands`), and `a_shell_takes_the_place_of_a_box_in_any_list` holds it.

**Done when** the add of the whole feature leaves each body once here, a box that another group lists gives way to its shell there or the button says that it stays, and a row says so. `Scene::holds` in `crates/viewer/tests/one_body_at_a_time.rs` takes the scene as it is.
