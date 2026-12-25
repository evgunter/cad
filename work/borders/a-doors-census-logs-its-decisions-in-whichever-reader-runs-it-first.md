---
id: a-doors-census-logs-its-decisions-in-whichever-reader-runs-it-first
kind: issue
title: A door's census logs and counts its decisions in whichever reader runs it first, so a reader's log depends on which other reader ran before it
status: open
opened: 2026-11-28
priority: P2
cost: M
---



Found by the BOXFINISH node-store unit (`boxfinish/node-store`), by
reading; no row is red on it yet.

**What happens.** A `⊔` door's census (`product::Census`, and a cut's
or a meet's that keeps its operand's pieces) is set on the value by the
wire (`eval::wire::wire_assemble`, `eval::wire::distribute::assembled`)
and runs lazily, once, the first time a reader asks for its verdict
(`Census::verdict`, a `OnceLock`; readers reach it through
`Carry::kept` in `eval/wire.rs`). Its graft, gate and census decisions
go through the K-funnel into the frame that is open at that moment,
which is the FIRST reader's node bracket, and at the symbolic scalar
into that reader's node scope. Every later reader of the same door, or
of a copy or pick carrying the same `Arc<Census>`, gets the verdict
without deciding, so its `verdicts`, `escalations` and record lack the
census's decisions.

**Why it matters.** A node's verdict log is a function of the node's
inputs only if the census decisions land in a node that does not depend
on who read first. Today:

- within one evaluation, which reader logs the census is fixed by the
  evaluation order, so a reader's log depends on the order of its
  siblings, not on its own inputs alone;
- with the evaluator's prior (an edit, D4), a reader rebuilt after the
  edit can read a door served from the prior whose census an earlier
  run's reader already ran: the rebuilt reader's log then lacks the
  census decisions a fresh evaluation's reader holds;
- the verdict vector (`drive::certifying_vector`) and E6's leaf
  comparison (`[ev]` PR 7700) read those logs.

**What the store did about it.** It is excluded, not cured: a drive's
node store neither serves nor publishes a node whose value, or any
input it stands on, carries a census or pieces (`Carry::touches_census`,
`eval_node_in` and `eval_node` in `crates/editor-core/src/eval/mod.rs`;
`crates/editor-core/src/eval/store.rs`'s "What is not served"), so every
door and every reader of one is built in every leaf, as with the store
off.

**Owed.** A census whose decisions belong to the door and not to its
first reader: logged on the door's own value (or replayed into each
reader's frame, as a certificate read relogs its derivation), so that a
reader's log is a function of its inputs. Then the store's exclusion
can go. A row: two readers of one door evaluated in both orders, and a
reader rebuilt over a prior's door, each holding the log a fresh
evaluation holds.

- 2026-12-13 — the same holds for the symbolic record a census's gather leaves (BOXFINISH's gather-records review). Since that unit the census gathers over its door's own record whoever asks (`product::Census`'s `record`), so what it READS no longer follows the asker; what it LEAVES still does. One `⊔` of two cylinders (`the_gather_reads_the_records_of_what_it_gathers::two_cylinders`), asked first by a union reading a copy of the door (through `Carry::kept`, inside the union's scope) and, in another replay, first by the product's gather: the same registrations read and the same counts, and a `Product::sym` with 692 roots of different ids each way; the same with the gather's reads switched off, so it is the scope the census runs in, not what it reads. The reviewer's row `review_gather_records::a_doors_census_reads_one_record_whoever_asks_first` compares the read count only, and says why. (gather-records lane, from its review)
- 2026-12-13 — a `⊔` door's gate no longer runs in its census verdict's first reader (BOXFINISH's gather-taker-census lane, `boxfinish/gather-taker-census`). At the box scalars the gate runs once per value (`topo::Replay`'s gate run), each taker relogs its record, and `Decided::censused` reads the run without logging, as `f64`'s door already did. Row: `a_gather_records_its_gate_once_at_every_taker::a_census_verdict_read_of_a_gather_logs_nothing_and_its_gate_runs_once`. What is left here:
  - the gather's own session-box ask (`eval::framed::Framed::graft_into` → `topo::session_box_at`), one verdict, still logged by whichever reader reads the census first, at every lane. Two takers of one `⊔` differ by it at `f64` as at the box lanes (`two_takers_of_one_gather_hold_the_witness_record_at_every_lane` holds them taker by taker for that reason);
  - the cut's and the meet's censuses (`eval::wire::distribute::assembled`), not touched.
- 2026-12-13 — the first-reader residue reaches the parallel scheduler (from the review of PR 9192, NOTE-1, reproduced by the reviewer on `boxfinish/review-gather-taker-census`). Four takers of one `⊔`, evaluated with `EvalOptions { parallel: true }`, each hold 293 entries, at `f64` and at `Interval` alike. Sequentially they hold [293, 292, 292, 292]. Concurrent first readers of the census verdict each log the gather's session-box ask (`Framed::graft_into`), where one sequential first reader logs it once. That contradicts `eval/schedule.rs`'s "the two paths produce the same `Evaluation`". The gate's record is not in it: each taker holds it once, by `topo::Replay`'s one gate run. What is left is the read's own ask, which is this row.
- 2026-12-24 — two more results are kept with the value they were read off, and so are decided in their first reader's frame (`ux/unrelated-edits`): the gather of a value read whole (`product::KeptGather`) and whether a body's pieces can be counted (`eval::Framed::countable`). Neither is handed to a reader under a symbolic session or a shape report (`geom_core::sym::decisions_are_thread_portable`), so a symbolic receipt holds every decision its readers read (`a_leaf_served_its_values_counts_its_products_gather`). What is left here is the K-funnel's log at a scalar with no session: a second landing over one value logs neither the gather's decisions nor the shells' roles. No node reads either, so no node's own log depends on it; only a caller that brackets `product_recorded` or `run_checks` sees it. Later the same day (`perf/count-solids`) the second went: the connectedness check decides nothing over a finished body, so `Framed::countable` is no more and only the gather is left.
- 2026-12-24 — **the K log is cured** (`ux/census-log`). A door's counting is kept with what running it decided (`product::Counted`), and every reader relogs that, the first as the rest (`Census::verdict`, through `geom_core::k_stats::Replayable::replay`): a union's, a cut's and a meet's alike, so the gather's own session-box ask is on every reader's log too, serially as side by side. The gather kept with a value does the same (`product::KeptGather`). Rows: `a_readers_log_follows_from_what_it_reads` (each door's readers one after another, side by side, and rebuilt over an earlier run, at `f64`, `Interval` and `Sym<Interval>`, each held to what the reader logs evaluated alone; and two landings of one evaluation) and `a_gather_records_its_gate_once_at_every_taker::four_takers_of_one_gather_hold_one_log_whoever_asks_first`. For a union whose counting decides nothing, what parted was the marks alone, so its readers held equal verdict counts and unequal logs. **What is left is the symbolic record**:
  - what a counting's gather leaves in the session (its roots and counts) is still its first reader's alone, and minted in that reader's scope;
  - a `⊔`'s gate, at a symbolic scalar whose lane runs it at its first taker (`topo::Replay::gate`), counts in that taker alone too, though its log is every taker's;
  - so the drive's store exclusion (`Carry::touches_census`, `store::bars_the_store`) stays.
- 2026-12-25 — **the symbolic record is cured too, and the store's exclusion is gone** (`ux/census-log-sym`). A counting and what it left, on the log and in the symbolic session, are kept as one (`geom_core::k_stats::Left`), and every reader is given both by one door (`serve_or_derive`), the first as any other: the counting is made in a scope that leaves the reader that asked nothing (`geom_core::sym::MintScope::kept`). A `⊔`'s gate is kept the same way (`topo::Replay::gate`), in a scope named by the leaf's maker, a mirror included. Its decisions are its takers', once per take, in the record as on the log (`docs/predicate-dimension-audit.md` F34), and a counting reads its registrations alone. `Carry::touches_census` and `store::bars_the_store` are removed: a drive serves a door, its census with it, and that door's readers. An intersect of a door with pieces asked its counting twice, and asks once now. Rows: `a_readers_log_follows_from_what_it_reads`, `review_gather_records`, `a_drive_serves_a_node_result_once::a_served_doors_readers_hold_its_census` and `review_10874`. Nothing that this row asked for is left; BORDERS closes it.
