---
id: main-red-three-torus-ring-rows-read-their-winding-verdict-count-off-the-pin-again
kind: issue
title: Main red (slow set): three chord_join::torus_ring_rows read their winding's verdict count off its pin again (11,441,280 against 10,333,440 and two like it)
status: open
opened: 2026-12-19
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
