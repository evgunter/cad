---
id: main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-the-pin-again
kind: issue
title: Main red (slow set): three chord_join::torus_ring_rows read their winding's verdict count off its pin again (11,441,280 against 10,333,440 and two like it)
status: closed
opened: 2026-12-19
closed: 2026-12-25
priority: P2
---

Filed by BOXFINISH's two-doors lane (PR 9104's fix pass), which met it running the rows its diff moves.

Three slow-set rows of `crates/topo/src/chord_join/torus_ring_rows.rs` read their winding's verdict count off the pin (`:373`, "twenty times the verdicts the winding records, per run"). They fail alike on main `4cf0f2d763` and on the PR's head:

| row | reads | pin |
|---|---|---|
| `a_run_on_the_tubes_top_or_bottom_circle_winds_its_island_as_the_oracle_does` | 11,441,280 | 10,333,440 |
| `a_torus_ring_run_winds_its_island_as_the_oracle_does` | 14,362,560 | 13,007,040 |
| `a_run_on_a_spiric_oval_winds_its_island_as_the_oracle_does` | 14,691,840 | 13,323,840 |

- **Reproduced** on main `4cf0f2d763` in a clean worktree: `cargo nextest run --all-features -p topo --lib -E 'test(/^chord_join::torus_ring_rows::/)'`, 2 of 5 passing.
- The two earlier rows for this pin (`main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-its-pin`, `…-off-its-new-pin`) are closed, so this is a third move.

**Owed.** Bisect the move on main, then either re-take the pin with the move's cause named or fix the cause. The row's message says a change here moves the K record.

- 2026-12-20: the reproduction above used `--all-features`, which turns on `topo/per-op-postcondition`, a feature the gate holds out. PR 9104's delta review measured at the gate's features on merged main `79b9c10515`, and read the same three counts (11,441,280, 14,362,560, 14,691,840). That is the measurement of record.

- 2026-12-22 (SPLICE, `splice/gap-end-escalates`): that branch moves these counts again, by its own reads: `cross` reads each span end against the surface on an answer with no window (`curve_face_end_run_at`, C5's end pass). Measured at the branch's head: 12,437,760, 15,633,600 and 16,011,840 (twentieths per run 16,195, 16,285, 16,679), against main's 11,441,280, 14,362,560 and 14,691,840 at its base `3c1e9da0c27`. The branch re-pins to its own counts, which carry main's unexplained move as well; the bisection this row owes is unchanged by it.

- 2026-12-23 (SPLICE, `splice/gap-end-escalates`, second review's fix pass): the branch pins these rows in fortieths of a verdict per run, not twentieths as the note above reads (29,746 / 30,508 / 29,505 at its merged head before this pass). The fix pass reads each span end unless a window holds it, so an answer with windows now reads its ends too (`curve_face_window` against each end, and `curve_face_end_run_at`): 29,834 / 30,618 / 29,540 fortieths per run (islands, spiric, crest), measured locally at the default ε. Main's own pins and the bisection this row owes are unchanged by it.

- 2026-12-24 (SPLICE, PR 9793 landing): merged with main `b8099e9eab`, the counts moved again with main's own changes (none of the branch's code moved between the two merges): 29,124 / 29,972 / 28,940 fortieths per run for the torus ring, the spiric oval and the tube's top or bottom circle (29,834 / 30,618 / 29,540 with main `c060071bba`), the same at ε 1e-6, the default and 1e-12. The branch re-pins them there; the move is PR 10213's, as traced below.

- 2026-12-24: the counts moved again and are now under the pin: 10,103,040, 12,666,240 and 13,013,760, in the table's order. Main `c5554187f4` and PR 10336 read the same three (runs 51503152426 and 51501646979).

## A fourth move, traced and re-pinned (2026-12-24, PR 10227)

The counts above no longer hold: main `30322aaef42` reads the old pins and
passes all five rows. The next move is downward, and is PR 10213's merge.
Main's `f465a24d095`, its first parent, passes, and `797954be5c8`, the
merge, fails three:

| row | read before | reads after | pin, in twentieths a run |
|---|---|---|---|
| `a_torus_ring_run_winds_its_island_as_the_oracle_does` | 13,007,040 | 12,666,240 | 13,549 → 13,194 |
| `a_run_on_a_spiric_oval_winds_its_island_as_the_oracle_does` | 13,323,840 | 13,013,760 | 13,879 → 13,556 |
| `a_run_on_the_tubes_top_or_bottom_circle_winds_its_island_as_the_oracle_does` | 10,333,440 | 10,103,040 | 13,455 → 13,155 |

**The cause is one verdict where there were two.** 10213 reads whether a
parameter lies in its span as one distance from the nearer end, and not once
for each end. By predicate, only `RingPathRead::InSpan` differs between the
two commits, and it halves exactly: 34,080 → 17,040, 31,008 → 15,504 and
23,040 → 11,520. Every winding still reads the oracle's. The PR says that no
pin moves in the fast sets; these rows are in the slow set.

Left open here for GREEN: what moved the counts up to 11,441,280 and back
before `30322aaef42` was not looked at.

## A fifth move, not traced (2026-12-25, filed by CONESLOPE, PR 10890)

Main `d62e6b56e91` reads three counts far under the pins, and the PR's head reads the same three. The nightly at `977a256b551` passes these rows, so the move came after it.

| row | reads | pin |
|---|---|---|
| `a_run_on_the_tubes_top_or_bottom_circle_winds_its_island_as_the_oracle_does` | 14,668,800 | 22,225,920 |
| `a_run_on_a_spiric_oval_winds_its_island_as_the_oracle_does` | 19,130,880 | 28,773,120 |
| `a_torus_ring_run_winds_its_island_as_the_oracle_does` | 19,146,240 | 27,959,040 |

These are in fortieths of a verdict, as the pins are now.

**Traced (2026-12-25, ATTEMPTS, with PR 11053): PR 11011's merge.** Each commit
built alone, the slow set at the default ε:

| commit | |
|---|---|
| `043cbbfaedf`, PR 10891's merge, with PR 10504 in it | passes |
| `751930564ab`, the first parent of PR 11011's merge | passes |
| `dc204bac288`, PR 11011's merge | red |
| `3db1595eee8`, the first parent of PR 10503's merge | red already |

By predicate, the three rows' records together. Nothing else moved:

| predicate | before | after |
|---|---|---|
| `SpanRead::EndChord` | 347,904 | 131,136 |
| `SpanRead::EndSide` | 301,824 | 85,056 |
| `EndRunRead::Off` | 284,208 | 85,056 |
| `EndRunRead::At` | 196,992 | 179,376 |
| all | 1,973,952 | 1,323,648 |

These are the end rule's readings, of where a root stands to a span's end. Every
winding still reads the oracle's side. PR 11011 says that an answer leaves
nothing of the walk on the record, decided readings included, which would
explain the fall. **Not checked in its code**: whether these readings are left
off the record or are asked less. That and the pins are its lane's.

## The fifth move, traced; the count comes out (2026-12-25, BOXFINISH)

**It is PR 11011's merge, `dc204bac288`, and it left readings off the record. It asks nothing less.**
Measured by ATTEMPTS over the three rows (their comment on that PR): the first
parent `751930564ab` passes and the merge is red. A count of asks beside the
verdicts, in a throwaway build of both commits, over
`a_torus_ring_run_winds_its_island_as_the_oracle_does`:

| predicate | asked, before | asked, after | on the record, before | after |
|---|---|---|---|---|
| `SpanRead::EndChord` | 122,880 | 122,880 | 122,880 | 49,440 |
| `SpanRead::EndSide` | 105,984 | 105,984 | 105,984 | 32,544 |
| `EndRunRead::At` and `Off`, one question | 186,432 | 186,432 | 169,536 | 96,096 |

These three alone moved on the record. They are what places a root past
the span, and that root is the carrier's and not the span's
(`PAST_THE_SPAN`, `crates/geom-brep/src/curve_face/cross.rs`), so no answer rests
on them. One count of asks moved, and upward: `PeriodRow::NearMark`, 431,520 to
448,416, which is on no record.

**A total of verdicts says nothing of a winding.** Each of its moves was a reader
changing what it records of one path, and none was the winding asking another
path. What the winding promises is which paths it asks: every point of the outer
loop, and of each its paths up to the first that decides. The rows now count those
paths, exactly, for each run. They hold the same on both sides of PR 11011, and go red
with one path more of each point, and with one point fewer. The three pins are
gone, and so is what this row still owed: a reader's record may move as it likes.
