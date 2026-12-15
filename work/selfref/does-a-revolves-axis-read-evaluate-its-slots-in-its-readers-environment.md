---
id: does-a-revolves-axis-read-evaluate-its-slots-in-its-readers-environment
kind: issue
title: Does a revolve's axis, read by a pose, evaluate the revolve's slots in its reader's environment, and can a member reader's differ from the revolve's?
status: open
opened: 2026-12-06
priority: P3
cost: M
---



A question, found beside the one-walk unit's review (PR 8456), not measured.

`crates/editor-core/src/eval/wire/pose.rs`, `output` (the revolve arm, port
1): the axis a pose reads off a revolve is built from
`slots::eval_slots(revolve, env)`, where `env` is the **reader's**
parameter environment, not the one the revolve was evaluated in. The
revolve's origin and direction slots are its own expressions; in a
member's evaluation the reader's environment binds the reader's index
values, and a revolve outside the binder was evaluated without them.

**Owed:** a document where the two environments give the revolve's
slots different values (a revolve read by a per-member pose whose slots
read an index the reader binds, if the door admits one), and either a
row holding the reader to the revolve's own axis or the sentence saying
why no door admits the difference.
