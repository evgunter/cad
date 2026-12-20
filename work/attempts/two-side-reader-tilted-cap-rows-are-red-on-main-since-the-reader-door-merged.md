---
id: two-side-reader-tilted-cap-rows-are-red-on-main-since-the-reader-door-merged
kind: issue
title: Two side-reader tilted-cap rows the reader door added are red on main: one reads a point Out where it pins an unanswered reading
status: review
opened: 2026-12-20
priority: P0
cost: M
---


## Finding (2026-12-20, filed by the EMBED orchestrator)

Two rows in `crates/topo/src/side_reader_tilted_cap_rows.rs` fail on main at `90e3bf07e6`, in the gate's `test` env (`topo --lib`):
- `side_reader::boxed_brick_rows::tilted_cap_rows::an_unanswered_side_reading_leaves_one_escalation_on_one_thread_and_many` panics at :356: "no ray and no volume reads at ±0.45, (-0.45, 0.6): Ok(Ok(Out))".
- `side_reader::boxed_brick_rows::tilted_cap_rows::review_a_box_answering_on_another_aim_holds_its_witness_record` panics at :491: "boxes that answer on another aim than their witness: 0".
- `side_reader::boxed_brick_rows::tilted_cap_rows::a_side_read_on_another_aim_is_every_members_side` panics at :435: "some box answers on another aim than its witness" (added 2026-12-20 by the trace below; the gate's fail-fast run stops before it).

**How it was found.** The hosted gate on PR 9629 (EMBED share-nothing) went red on them (run 50587660135, job `test (kernel)`, head `0ef0338188`). The EMBED lane then reproduced both failures with that PR's one topo hunk (`crates/topo/src/cover.rs`) reverted to main's. So topo's source is main's, and the rows are red on main itself.

**Where they came from.** The rows reached main with the reader door (PR 8457, merged `c038b6a58b` at 2026-12-20 05:18Z), through `c27604f375` and the review commits `a3d01b1092`, `4aa9e0dd05` and `f240e9f42f`. The gate on 8457's head `10cf9339d2` reads `cancelled`, not success. The only topo change merged after 8457 is two lines in `census.rs` and `props.rs`, from `restfront/planar-loop-simple` (PR 9602, whose head did not contain 8457). Which side of that pair turns the reading `Out` was not traced.

**Not known:**
- whether `Out` is a correct reading the rows did not expect, or a wrong one;
- which change turns it.

**Band.** P0: it is red on main, so every PR that runs topo's fast set is red until it clears.


## Trace (2026-12-20, EMBED lane, at main `597a26167`)

**The turn is the read door (PR 8459), not PR 9602.** PR 9602 (`f84663bb3`) changes no `.rs` file: its diff is four files under `work/`. The three rows are red on 8457's own head `10cf9339d2`, and the 8457 merge `c038b6a58b` is tree-identical to it, so nothing merged to main after 8457 turns them. On the reader door's first-parent chain they are green at `cc3bf2640` and red at the next commit, `ef18c0bda` ("Merge remote-tracking branch 'origin/main' into boxfinish/reader-door"), which brings in main through `f654f789c`. Merging main's code merges one at a time into `cc3bf2640`: green with PR 9614 (`770ef2e48`), green with PR 8408 (`a2e32723f`), and the only code merge left is PR 8459 (`boxfinish/read-door`, `38b58a526`).

**The read door's one condition turns all three.** On main, with `opens` in `crates/geom-core/src/sym/read.rs` made to return `false` (the door shut, a local experiment and not a fix), all six `tilted_cap_rows` pass. With it open, as shipped, the three fail. The door reads a margin that the value and the identity test leave unsettled on its expression's enclosures. Those enclosures are tighter than the value's operation-by-operation interval, so the first aimed ray now decides over boxes it could not decide before.

**What the reader reads, door open and shut** (`side_at_infinity`, the volume refusing; "aim" is `door_watch`'s `at`; every `f64` member across each box at f = −1, −0.5, 0, 0.5, 1 reads `Out` on aim 0):

| tilt | half | door shut | door open |
|---|---|---|---|
| (0, 0) | ≤ 0.25 | Out, aim 0 | Out, aim 0 |
| (0, 0) | 0.35, 0.45 | Out, aim 1 | Out, aim 0 |
| (0, 0) | 0.5, 0.54 | unanswered | Out, aim 0 |
| (0.3, 0.2) | 0.05 | Out, aim 1 | Out, aim 0 |
| (0.3, 0.2) | 0.1 to 0.54 | unanswered | Out, aim 0 |
| (−0.45, 0.6) | 0.0125, 0.05 | Out, aim 1 | Out, aim 0 |
| (−0.45, 0.6) | 0.1 to 0.45 | unanswered | Out, aim 0 |
| (−0.45, 0.6) | 0.5, 0.54 | unanswered | unanswered |
| (0.6, −0.45) | 0.05, 0.1, 0.15 | Out, aim 1 / unanswered | Out, aim 0 |
| (0.6, −0.45) | 0.2 to 0.5 | unanswered | Out, aim 1 |

**`Out` is correct.** The side at infinity of a brick whose stated normals face outward is `Out`, the exterior being the unbounded side. Over (−0.45, 0.6) at ±0.45, every member has a top `z = t − 0.45x + 0.6y` with `t ∈ [0.55, 1.45]` over `[0, 1]²`. Its lowest corner is `(1, 0)` at `t − 0.45 ≥ 0.1`, above the bottom `z = 0`. So every member is a valid upright brick, and its side at infinity is `Out`. The `f64` members read `Out`, which agrees. The row's ±0.45 was "found by its own report" as the widest unanswered box before the door. It is a measurement of the tier as it stood, not a property, and the door now answers it rightly.

**The two aim rows' floors measure a reroute the door removed.** Over `TILTS`, no box answers on another aim than its witness's once the door is open: each first aim decides over the box, so `rerouted` is 0 in both rows. Their answers are still every member's. What is gone is their witness, not their property.

**The moved witnesses hold the rows' properties** (a local run, not committed). Row 1 at (−0.45, 0.6) ±0.5 is still unanswered with the door open, and its members are valid bricks (lowest corner 0.05). The two aim rows read with (0.6, −0.45) added beside `TILTS`, which answers on aim 1 against its witness's aim 0 at ±0.2 to ±0.5. The record row's widths become [0.0125, 0.05, 0.2, 0.25, 0.35]. All six rows pass. Row 1 at ±0.5 costs 3.1 s alone, against 0.18 s at ±0.45: an unanswered box is read in full by the door nine times. So it goes in the slow set, or reads fewer times.

## Fixed (2026-12-20, EMBED lane)

**Cause.** The read door's one condition, `opens` in `crates/geom-core/src/sym/read.rs` (PR 8459), was merged into the reader door at `ef18c0bda`. It lets the first aimed ray decide over boxes that the value's own interval left undecided. The rows' witnesses were measurements of the tier before that door: an unanswered box at ±0.45, and boxes rerouted to a later aim over `TILTS`. The door answered the first and removed the second.

**The readings are correct.** Each new answer is `Out`, the side at infinity of an upright brick. The members' lowest cap corner is above the floor at every width read, and every `f64` member reads `Out` on its first aim (the Trace above). The code does not move. The rows move to new witnesses, each measured on main `597a26167` with the door open:

- `an_unanswered_side_reading_leaves_one_escalation_on_one_thread_and_many` reads ±0.5 over (−0.45, 0.6), which no aim answers. It now asserts its expectation before reading the box: each member at f = −1, −0.5, 0, 0.5, 1 is upright (its lowest corner > 0) and reads `Out` on aim 0.
- Both aim rows read `REROUTING` = (0.6, −0.45), whose box answers on aim 1 at ±0.2 to ±0.5 against its witness's aim 0.
  - `a_side_read_on_another_aim_is_every_members_side` reads `TILTS` and `REROUTING`, at its six widths and ±0.5. The ±0.5 box over (−0.45, 0.6) is unanswered, so a later aim that answers past set-aside readings meets the member check there.
  - `review_a_box_answering_on_another_aim_holds_its_witness_record` reads only `REROUTING` at ±0.2, ±0.25 and ±0.35. No other box reroutes, so the rest of its old grid compared nothing.
- Their docs say each witness is measured and why a sym change could remove it. The floors stay: a removed witness fails, it does not pass empty.
- Cost, alone at opt 1 (the gate's build):
  - The member row (0.64 s, in the slow set before) and the unanswered row (0.48 s) are in the slow set. At two reads plus two threads the unanswered row is still 0.35 s, so it keeps four of each.
  - The record row is 0.10 s and stays in the fast set.

**Mutants** (each run against the six `tilted_cap_rows`; each reverted; a1, a2, c1 and c2 re-run against the record row's final grid):

| mutant | site | red | green |
|---|---|---|---|
| a1: an abandoned attempt's escalations reach the open frame | `read_in_turn_after` | unanswered, record | member, the other three |
| a2: an abandoned attempt's verdicts reach the open frame | `read_in_turn_after` | unanswered, record | member, the other three |
| c1 (M1's shape): every attempt's record lands on the caller's frame | `read_in_turn_after` | unanswered, record | member, the other three |
| c2 (M5's shape): the answering attempt's verdicts relogged beside its answer | `read_in_turn_after` | record | the other five |
| b: the door answers an unsettled meet on its midpoint's sign | `read_in` | none | all six |
| d: `opens` ignores `moves` | `opens` | none | all six |
| b′: a set-aside ray answers `In` | `side_at_infinity`'s face attempt | unanswered; record and member on their floors | the other three |
| b″: a set-aside ray answers `Out` | the same | unanswered; record and member on their floors | the other three |
| b‴: a set-aside ray past aim 0 answers `In` | the same | unanswered; member at its ±0.5 member check (green before ±0.5 joined its grid) | record, `a_tilted_boxed_cap_reads_only_its_members_side`, the other two |

b and d are pinned at their home: geom-core's `sym::read` and `sym::point` rows red nine times under b and twice under d (`at_a_zero_width_box_the_value_is_the_read`, `fixed_geometry_inside_a_wide_leaf_reads_its_plain_interval`). A midpoint guess cannot red these rows. The side at infinity of every member is `Out`, and the guessed margins here have the sign every member has (an enclosure of `[0, 0.31]`), so the guess is right. b″ is the same limit at the reader: only the unanswered row sees a guess of the right side.

