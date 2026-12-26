---
id: a-screw-with-its-numbers-as-symbols-costs-eight-seconds-a-turn
kind: issue
title: A screw built with its numbers as symbols costs about 8 s for each turn, so the coincidence walk takes minutes over a long thread
status: open
opened: 2026-12-24
priority: P1
cost: M
---

The coincidence walk replays a node with every variable a symbol
(`crates/editor-core/src/coincide/replay.rs` `with_replay_session`), and a
screw that a row reads is built again there. Measured on the square-wire
spring of `a_document_sweeps_along_a_screw` (2 mm climb, 4 cores, test
profile, one run each):

| turns | `f64` | `Interval` | `Sym<Interval>` in a replay session |
|---|---|---|---|
| 0.25 | 0.50 s | 0.27 s | 5.5 s |
| 1 | 0.56 s | 0.43 s | 11.8 s |
| 5 | 1.24 s | 1.21 s | 41.4 s |

So about 8 s a turn over a fixed 4 s, where `f64` pays under 0.2 s a turn.
The answers are right. A rod of twenty turns that rests on a block would
hold the `unproven-coincidence` check for minutes, by extension of the
table: that length was not run.

## Profile

Release build, 4 cores, one run each. An M6 rod in the replay's lane,
which is `Sym<f64>`, asked about one at-rest row
(`crates/editor-core/tests/zz_profile.rs`, `door <turns>`). The row is made
by hand and is not a true rest, so its answer is `unproven`: what is timed
is the replay. The second column keeps a spline's speed bounds for the
length of one session, an experiment behind `ZZMEMO`.

| turns | as it stands | bounds kept in the session |
|---|---|---|
| 0.25 | 0.88 s | 0.51 s |
| 1 | 1.95 s | 0.83 s |
| 3 | 5.20 s | 1.71 s |
| 10 | not run | 4.9 to 5.1 s |
| 20 | not run | 11.0 s |
| 40 | not run | 21.2 s |

- **The walls' fit and its certificate hardly show.** The net of symbolic
  poles is not where the time goes.
- **About nine tenths is the struts' speed bounds** (`speed_lower_bound`,
  `speed_upper_bound`, `crates/geom/src/curves/nurbs.rs`): 1,339 of 1,480
  samples at three turns. Each cuts every span of a strut into 32 pieces,
  and `session_memo` (`crates/geom/src/memo.rs`) keeps nothing inside a
  session, so every reader cuts them all again.
- With the bounds kept, they are still 526 of 615 samples at ten turns:
  one cut for each strut, over every span.
- Leaving them out altogether would put forty turns near 3 s. That is an
  estimate from the shares, not a run.

**No row of a rod that rests on a plate reaches the walk today.** The census
records none for that scene (one turn): it leaves four `UnrecordedContact`
and six `CensusUndecidable`, the latter since "the kernel cannot yet tell
whether curved faces of two parts touch". A union of the two is refused at
`f64` (`CurvedPairUnsupported`).

**Done when** a twenty-turn screw is replayed in about the time that a
one-turn one is, or the walk answers a row on a screw without building it.
