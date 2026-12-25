---
id: two-readers-of-a-pair-still-leave-their-route-on-the-log
kind: issue
title: Two readers of a pair of spans still leave their route on the log: the instance in one plane, and whether two stand apart past their shared ends
status: open
opened: 2026-12-25
---

`curve_pair::meet` records its answer and none of its readings
(`attempts/meet-records-its-answer`, 2026-12-25). Two readers beside it read a
pair of spans and do not:

- **`InOnePlane::meet`** (`crates/geom-brep/src/curve_pair/plane.rs`), for two
  spans given in one plane. It runs the same closed forms and leaves their
  route on the log, so a box and its member that take different ones part.
- **`apart_past_ends`** (`crates/geom-brep/src/curve_pair/beside.rs`), whether
  two spans stand apart past the ends they share. topo's door reads it off the
  log with the meeting (ledger row F54); any other caller has its pieces'
  verdicts on it.

The first holds the readings that are tried before a longer one and dropped
where they do not answer (`pose.rs` `first_road`: two spans proved apart, two
lines held off, two read whole or crossing), and one of its own: a joined end
off its carrier (`InPlane::span`, `MeetRead::EndOff`), which refuses where it
answers. No box is known to part on any of them there.

Done when each records its answer alone, held to its members as
`curve_pair/answer_rows.rs` holds `meet`.
