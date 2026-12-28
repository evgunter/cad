---
id: a-contacts-row-regular-question-is-named-as-the-step-inside-it
kind: issue
title: ContactRead::RowRegular names both a question's answer and a step inside its attempt
status: open
opened: 2026-12-24
priority: P3
cost: E
---

Found by the review of PR 10841 (read).

`geom-brep/src/contact.rs:826` (`Regular::about`) asks the reader door
`read_in_turn(ContactRead::RowRegular, ..)`, and the one step of its attempt
is `decide_positive(ContactRead::RowRegular, ..)`, line 828. So one name is
an answer on the node's record and a step off it.

No wrong answer is known. A reader of the symbolic layer's decisions, which
holds steps and no answers, cannot tell by name which of the two it has, and
a count of the name over a record and a count over the decisions are of
different things.

**What closes it.** A name of its own for the step, or a decision with no
question around it, since there is one attempt.

