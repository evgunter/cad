---
id: the-groups-walk-a-lists-variables-and-not-what-its-entries-show
kind: issue
title: The group reads what a list shows by a second walk, which passes over a member's index and a source
status: open
opened: 2026-12-24
priority: P1
cost: M
---

Found by the review of PR 10530. `lists::shows` (`crates/viewer/src/lists.rs`) says what an entry of a list shows: the node, which of its bodies, down sources and picks. The picture, the takeovers and the product's door ask it. `crates/viewer/src/group.rs` answers the same question by itself:

- `lists_in` and `copies_in_world` compare an entry's variable alone, so a list that reads a body through a source is not found.
- `bodies_listed` answers a family's variable for an entry that reads one member.
- `AsNow::read` works out the one member of an indexed entry by its own steps.

Two implementations of one logic, so a new kind of entry (a family less some members) has to be taught to both. It was left out of PR 10530 for its size: the group speaks in variables, and its rules for a body that has become several rest on them.

**Closes when** `group.rs` reads each entry through `lists::shows`, with rows for a group that lists a member, and one that lists a body through a source.
