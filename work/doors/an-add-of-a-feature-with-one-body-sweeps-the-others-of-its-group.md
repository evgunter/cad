---
id: an-add-of-a-feature-with-one-body-sweeps-the-others-of-its-group
kind: issue
title: An add of a feature that has one body also brings what other features made of the group's other bodies
status: closed
opened: 2026-12-29
priority: P2
cost: M
closed: 2026-12-29
---

Found while PR 12199 was mended, and measured there. Main does the same.

A group in the product lists a pattern of three boxes. One feature is a shell of box 0, and another a shell of box 1. An add of the first says "Place Shell and Shell into the world and replace the pattern of Extrude[0] and the pattern of Extrude[1] with Shell and Shell in the product", and does that: box 1 gives way to its shell too, which nobody asked for. With a split of box 1 in place of the second shell, its two halves come.

An add of one body **of a feature of each member** changes nothing but that body and what it was made of. A feature with one body has no member to ask for, so its add is one of the whole feature (`group::Asked::Whole`), and that is the sweep of the group's list (`AsNow::read`, `crates/viewer/src/group.rs`).

**The question**: whether an add of a feature's only body is an add of one body (`AsNow::read_as_shown`), and then which press brings a group's list up to date. Rows that press such a feature to do that today: `what_was_mended_since_takes_its_bodys_place_in_the_group` in `crates/viewer/tests/rows_in_lists.rs`, and `product_group::a_member_that_became_another_is_replaced_in_place`.

**Closed** with the two versions of one box: where the group lists a family that the one body was made of a member of, its add moves that member alone (`of_a_listed_family`, `crates/viewer/src/group.rs`). An add of a feature made of a body that the group lists by itself brings the list up to date, as before.
