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
- 2026-12-24 — **`eval/schedule.rs`, which the 2026-12-13 scheduler note quotes, goes with PR #10701**: a node starts once what it reads has settled, so which reader asks a census first now follows from what finishes first. The rule that this breaks ("no record depends on what finished first") is on two design pages, DESIGN's Band 1 and "The schedule" in `crates/editor-core/README.md`, each with a *Not yet* that links here. **It stays P2 all the same**: the one effect measured is the gather's one session-box ask, present or absent in a reader's verdict log, and no node reads that log. (ux/as-it-settles lane)
- 2026-12-24 — **A design for the cure** (ux/as-it-settles lane, from reading; nothing of it is built). A store of results that outlives a run (`work/doctail/evaluation-has-no-resident-cache.md`) needs it, since there an equal key has to mean an equal record.
  - **What is kept.** What the census decided, beside its verdict: `Census::verdict`'s `OnceLock` holds the product and a `geom_core::k_stats::Replayable`, set together. `k_stats::run_replayable` makes both. Not a raw `Recorded`: `work/boxfinish/three-holders-relog-a-kept-record-without-asking-whether-it-is-exact-here.md` says why.
  - **Where it is written.** Into the frame of every asker, the first included, by the one function: where the record is exact in the asker's scope (`Replayable::here`) it is relogged, and where it is not the census is derived again there. Two askers at once each derive, which is what they do today, and the log of each is its own derivation's, equal to the kept one. A refusal is not kept today, so each asker logs it in full already. `k_stats::replay_or_derive` is this whole rule, but in a test build it derives every held value again as a check, which moves the rows that count gathers (`GATHERS`).
  - **The gate's part stays as it is.** `Decided::censused` reads a `⊔` leaf's gate unlogged and each taker relogs it (`topo::take`), so the kept record holds only what the gather asks of its own, and nothing is logged twice.
  - **Every asker**: `product::assemble_gathers`, the gather of a body that a door assembled (`product.rs`, the `census.verdict(doc, tol)?.fresh()` arm), and `Carry::kept` (`eval/carry.rs`), which is the one inside a node's frame. `Carry::kept` drops the refusal with `.ok()`, and what the refusal logged stays.
  - **The symbolic record is a second half.** What the gather leaves (`Product::sym`) has roots that follow the scope it ran in (the note of 2026-12-13 on gather records). A relog does not touch it. I would open the gather's scope as the door's own, named by the door's node, so that its ids are the same whoever asks. I have not checked that nothing else reads the asker's scope there.
  - **What moves.** The serial logs at every scalar: a reader after the first gains the session-box ask, so the four readers of the scheduler note hold 293 each. In the tests: `two_takers_of_one_gather_hold_the_witness_record_at_every_lane` can hold the takers equal to one another, and its doc says today why it does not; `a_census_verdict_read_of_a_gather_logs_nothing_and_its_gate_runs_once` stays as it is; `review_gather_records::a_doors_census_reads_one_record_whoever_asks_first` can compare the records whole. Any digest over verdict logs of a document with a `⊔` read twice moves too; I have not listed those.
  - **What it lets go**: `store::bars_the_store` and `Carry::touches_census`, with `a_doors_census_is_run_by_a_reader_in_every_leaf`, which then says that a served door's reader logs what a fresh one logs.
  - **Not known**: whether the cut's and the meet's censuses (`eval::wire::distribute::assembled`) leak more than the one ask. They go through the same `Census::verdict`, so the same cure should hold them; nobody has measured one.
  - **Rows**: two readers of one door, asked in both orders, at `f64`, `Interval` and `Sym<Interval>`; a reader rebuilt over a prior's door against a fresh evaluation; the same for a cut's and a meet's door; and four readers under the drawn schedules of `EvalOptions::rehearsal`.
- 2026-12-24 — **Measured on PR #10701's schedule** (ux/as-it-settles lane; at `f64`, a pool of four, four takers of one `⊔` made by `gathered(0.01, 4)` in `a_gather_records_its_gate_once_at_every_taker`). Serially the takers hold [311, 292, 292, 292] entries. In parallel one to three of the four hold 311, and which ones changes from run to run: [292, 311, 292, 292], then [292, 311, 311, 292], then [292, 311, 311, 311]. Eight drawn schedules give the same two counts. The difference is always 19 entries, all of role `Check` and all from the one session-box ask (`geom_brep::SessionBoxRead`: one `Reach`, eighteen `StoredReach`). It was one entry when the note of 2026-12-13 was measured; I have not looked for what changed. So the row that holds the cure compares whole records, and not a count.
