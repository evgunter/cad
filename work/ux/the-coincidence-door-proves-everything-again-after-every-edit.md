---
id: the-coincidence-door-proves-everything-again-after-every-edit
kind: issue
title: After every edit the coincidence check proves again what it had proved, for seconds, whatever the edit changed
status: dispatched
opened: 2026-12-24
priority: P1
branch: ux/kept-proofs
---

## What a person sees

After any edit, the coincidence row stays pending for as long as the proofs take, though the edit
changed nothing they read. The picture is not held up: the door has a worker of its own.

Measured on main `a1375b37b` (release build, 4 cores, single runs, so to about a factor of two),
after an edit to a separate profile:

| Document | The door, per landing |
|---|---|
| a bar cut by two crossed bores | 0.6 s |
| a union of 12 blocks, each touching the next | over 14 s, and given up on there |

## Where it is

`DocSession::land` (`crates/viewer/src/session.rs`) hands the door a job, and
`coincide::prove` (`crates/editor-core/src/coincide.rs`) replays symbolically what the asking rows
read, from nothing, each time.

## What makes it more than a memo

- An `f64` content key is not enough to reuse a proof. A proof is about the document's
  expressions, and two expressions with one `f64` value are one key and two proofs.
- A proof also reads the stated mates and the variables, which are the document's and not one
  node's.

So a kept proof has to compare what it read (each row's cone as written, the mates and variables
it cites), and the question is whether to keep each row's answer or the replay's node values.
Either way an edit that leaves all of that alone would keep its settled answer.
