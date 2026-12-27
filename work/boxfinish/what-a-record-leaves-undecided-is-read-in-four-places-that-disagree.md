---
id: what-a-record-leaves-undecided-is-read-in-four-places-that-disagree
kind: issue
title: What a record leaves undecided is read in four places that disagree, so a question that ran out is lost inside an attempt or a clear candidate
status: open
opened: 2026-12-27
priority: P1
cost: M
---


From the review of the drive's open-question rule (2026-12-27), demonstrated at
the doors of `k_stats`. No document is known.

| Home | Escalation | `Unread` name | `DoorRead::Unanswered` |
|---|---|---|---|
| `drive::open_question` | no, `drive::log_read` reads it | yes | yes |
| `k_stats`' `Frame::rests_since`, for a candidate read clear | yes | yes | **no** |
| `k_stats::read_in_turn_with`, beside an answer | yes | yes | **no** |
| `drive::log_read` | yes | no | no |

So an inner question that ends on no margin leaves one verdict where it is asked
bare, and none inside an attempt that answers or under a candidate that reads
clear. The drive then certifies over it where it should split. An inner candidate
left unread in the same place is kept.

**Cure**: one function in `k_stats` says what a record leaves open, and the four
read it.

**Waits for** the lane that moves the holders of `k_stats.rs`
(`open-records-held-for-a-later-answer-have-four-holders`).

**Done when** the four read one function, with a row for an unanswered question
inside an attempt that answers and one under a candidate that reads clear.
