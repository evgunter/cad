---
id: a-check-unlogged-nested-in-a-choice-scope-inside-an-attempt-is-dropped-with-that-scope
kind: issue
title: A check_unlogged nested in a choose or unlogged scope inside a reader-door attempt is dropped with that scope, so an answer may stand past it
status: open
opened: 2026-12-19
priority: P2
cost: M
refs: [8457]
---


Found by the reader door's second review (PR 8457). `check_unlogged`
(`crates/geom-core/src/k_stats.rs:1128`) hands its escalation to the
innermost open frame while an attempt of `read_in_turn` is open, so the
attempt's frame holds every undecided reading taken inside it. Where
the `check_unlogged` runs inside a `choose`/`choose_at`
(`k_stats.rs:1594`) or an `unlogged` scope (`k_stats.rs:1068`'s body)
that itself runs inside the attempt, the innermost frame is that
scope's bracket, which the scope drops: the attempt's frame never sees
the escalation, and an attempt that answers past the reading leaves no
cue on the node (condition 1 of ERROR-DESIGN E6 fails for it).

No production site is known to nest one in the other inside the side
reader's attempts today; the door's doc names the hole ("Edges").

## What would close it

`check_unlogged` hands its escalation to the frame of the open
attempt, not the innermost frame: the attempt's depth (`ATTEMPTS`)
names it, so the frame stack can carry which frame each attempt opened
and the forward can skip the scopes above it. A row: a
`check_unlogged` inside a `choose` inside an attempt that answers
leaves its escalation beside the answer.

- 2026-12-20 — moved from BOXFINISH to ATTEMPTS by the track split (BOXFINISH log, 2026-12-20).
